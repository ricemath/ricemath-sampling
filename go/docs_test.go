package sampling

import (
	"bytes"
	"fmt"
	"go/ast"
	"go/format"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

const docsOutputMarker = "<!-- expected output of go/example_test.go -->"

func readGoDoc(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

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
	doc := readGoDoc(t)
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
	doc := readGoDoc(t)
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
			var name bytes.Buffer
			if err := format.Node(&name, fset, pair.Value); err != nil {
				t.Fatal(err)
			}
			goName := strings.SplitN(name.String(), "[", 2)[0]
			if !strings.Contains(doc, "`"+goName+"`") {
				t.Errorf("docs/go.md: missing function %s", goName)
			}
			count++
			return false
		})
	}
	if count != 45 {
		t.Fatalf("read %d functions from the API coverage map, want 45", count)
	}
}
