package sampling

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const docsOutputMarker = "<!-- expected output of go/example_test.go -->"

func docOutputDifference(doc, want string) error {
	_, after, found := strings.Cut(doc, docsOutputMarker+"\n```text\n")
	if !found {
		return fmt.Errorf("docs/go.md: missing expected output block")
	}
	got, _, closed := strings.Cut(after, "\n```")
	if !closed {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	firstLine := strings.Count(doc[:len(doc)-len(after)], "\n") + 1
	for i := 0; i < max(len(actual), len(expected)); i++ {
		a, e := "<missing>", "<missing>"
		if i < len(actual) {
			a = actual[i]
		}
		if i < len(expected) {
			e = expected[i]
		}
		if a != e {
			return fmt.Errorf("docs/go.md:%d: output line %d: got %q, want %q", firstLine+i, i+1, a, e)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := must(os.ReadFile("example_test.go"))
	fset := token.NewFileSet()
	file := must(parser.ParseFile(fset, "example_test.go", source, parser.ParseComments))
	blocks := regexp.MustCompile("(?m)^```go\n([\\s\\S]*?)\n```$").FindAllStringSubmatch(doc, -1)
	var outputs []string
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Body == nil {
			continue
		}
		body := string(source[fset.Position(fn.Body.Pos()).Offset:fset.Position(fn.Body.End()).Offset])
		_, marked, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		code, rest, ended := strings.Cut(marked, "\n\t// docs:end")
		if !ended {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		matched := false
		for _, block := range blocks {
			matched = matched || block[1] == code
		}
		if !matched {
			t.Errorf("docs/go.md: missing exact go block for %s:\n%s", fn.Name.Name, code)
		}
		_, output, found := strings.Cut(rest, "// Output:\n")
		if !found {
			t.Fatalf("%s: missing Output", fn.Name.Name)
		}
		var lines []string
		for _, line := range strings.Split(output, "\n") {
			line = strings.TrimSpace(line)
			if strings.HasPrefix(line, "// ") {
				lines = append(lines, strings.TrimPrefix(line, "// "))
			}
		}
		outputs = append(outputs, strings.Join(lines, "\n"))
	}
	if len(outputs) != 2 {
		t.Fatalf("got %d marked examples, want 2", len(outputs))
	}
	want := strings.Join(outputs, "\n")
	if err := docOutputDifference(doc, want); err != nil {
		t.Fatal(err)
	}
	// Given a changed displayed output, the check must identify its document line.
	changed := strings.Replace(doc, docsOutputMarker+"\n```text\n", docsOutputMarker+"\n```text\nchanged ", 1)
	if err := docOutputDifference(changed, want); err == nil || !strings.Contains(err.Error(), "output line 1:") {
		t.Fatalf("changed output was not diagnosed: %v", err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	fset := token.NewFileSet()
	file := must(parser.ParseFile(fset, "weighted_reservoir_test.go", nil, 0))
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			value := pair.Value
			if indexed, isIndexed := value.(*ast.IndexExpr); isIndexed {
				value = indexed.X
			}
			ident, ok := value.(*ast.Ident)
			if !ok {
				t.Fatalf("docs table: value %T is not an identifier", value)
			}
			goName := ident.Name
			if !strings.Contains(doc, "`"+goName+"`") {
				t.Errorf("docs/go.md: missing function %s", goName)
			}
			count++
			return false
		})
	}
	if count != 46 {
		t.Fatalf("read %d functions from the API coverage map, want 46", count)
	}
}

func goFile(t *testing.T, name string) string {
	t.Helper()
	return string(must(fs.ReadFile(os.DirFS("."), name)))
}

// firstMarkedExample returns the code and the output of the first docs:start part of example_test.go.
func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	body := goFile(t, "example_test.go")
	_, marked, _ := strings.Cut(body, "// docs:start\n")
	code, rest, ok := strings.Cut(marked, "\n\t// docs:end")
	if !ok {
		t.Fatal("example_test.go: missing docs:end")
	}
	code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
	_, out, _ := strings.Cut(rest, "// Output:\n")
	var lines []string
	for _, line := range strings.Split(out, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "// ") {
			break
		}
		lines = append(lines, strings.TrimPrefix(line, "// "))
	}
	return code, strings.Join(lines, "\n")
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := goFile(t, "README.md")
	if !strings.HasPrefix(readme, "# sampling, for Go\n") {
		t.Fatal("README.md: must start with # sampling, for Go")
	}
	pos := 0
	for _, heading := range []string{"## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"} {
		i := strings.Index(readme[pos:], "\n"+heading+"\n")
		if i < 0 {
			t.Fatalf("README.md: missing or misplaced section %q", heading)
		}
		pos += i + len(heading) + 2
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sampling.svg)](https://pkg.go.dev/ricemath.com/sampling)"
	if !strings.Contains(readme, badge) {
		t.Fatal("README.md: missing badge")
	}
}

func readmeBlock(t *testing.T, lang string) string {
	t.Helper()
	_, after, ok := strings.Cut(goFile(t, "README.md"), "```"+lang+"\n")
	if !ok {
		t.Fatalf("README.md: missing %s block", lang)
	}
	block, _, _ := strings.Cut(after, "\n```")
	return block
}

func textDifference(got, want string) error {
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(actual), len(expected)); i++ {
		a, e := "<missing>", "<missing>"
		if i < len(actual) {
			a = actual[i]
		}
		if i < len(expected) {
			e = expected[i]
		}
		if a != e {
			return fmt.Errorf("README.md: output line %d: got %q, want %q", i+1, a, e)
		}
	}
	return nil
}

func TestReadmeHoldsTheFirstExample(t *testing.T) {
	code, output := firstMarkedExample(t)
	var kept []string
	for _, line := range strings.Split(readmeBlock(t, "go"), "\n") {
		if line == "package main" || line == "func main() {" || strings.HasPrefix(line, "import") {
			continue
		}
		kept = append(kept, line)
	}
	if !strings.Contains(strings.Join(kept, "\n"), strings.ReplaceAll(code, "\n", "\n\t")) {
		t.Errorf("README.md: go block lacks the first marked example:\n%s", code)
	}
	if err := textDifference(readmeBlock(t, "text"), output); err != nil {
		t.Fatal(err)
	}
	// Given a changed output, the check must name the line.
	if err := textDifference("changed "+output, output); err == nil || !strings.Contains(err.Error(), "output line 1:") {
		t.Fatalf("changed output was not diagnosed: %v", err)
	}
}

func TestGoDocumentLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	fenceFree := regexp.MustCompile("(?s)```.*?```|`[^`\\n]*`")
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(fenceFree.ReplaceAllString(goFile(t, name), ""), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is neither relative nor https", name, target)
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	log := goFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(log, "`go/v"+Version+"`") {
		t.Fatal("CHANGELOG.md: missing tag form go/v" + Version)
	}
}

func TestNoReplaceLineInGoFiles(t *testing.T) {
	module := "ricemath.com/" + "sampling"
	bad := regexp.MustCompile(`replace\s+` + regexp.QuoteMeta(module))
	old := "github.com/ricemath/ricemath-sampling" + "-rust/go"
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		body := string(must(fs.ReadFile(os.DirFS("."), path)))
		if bad.MatchString(body) || strings.Contains(body, old) {
			t.Errorf("%s: names a replace line or the old path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
