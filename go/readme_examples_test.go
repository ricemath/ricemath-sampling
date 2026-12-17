package sampling

import (
	"os"
	"os/exec"
	"regexp"
	"strings"
	"testing"
)

// pageExample is a go block with the text block that follows it.
type pageExample struct{ code, want string }

func pageExamples(t *testing.T) (source string, examples []pageExample) {
	t.Helper()
	page := goFile(t, "README.md")
	_, after, ok := strings.Cut(page, "// source:start\n")
	if !ok {
		t.Fatal("README.md: missing source:start")
	}
	body, _, ok := strings.Cut(after, "// source:end")
	if !ok {
		t.Fatal("README.md: missing source:end")
	}
	blocks := regexp.MustCompile("(?s)```(\\w+)\n(.*?)\n```").FindAllStringSubmatch(page, -1)
	for i := 0; i+1 < len(blocks); i++ {
		if blocks[i][1] == "go" && blocks[i+1][1] == "text" {
			examples = append(examples, pageExample{blocks[i][2], blocks[i+1][2] + "\n"})
		}
	}
	return body, examples
}

// runPageProgram runs one main package inside this module and returns its output.
func runPageProgram(t *testing.T, code string) string {
	t.Helper()
	dir, err := os.MkdirTemp(".", "_pageexample")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil {
			t.Logf("remove %s: %v", dir, rmErr)
		}
	}()
	if err = os.WriteFile(dir+"/main.go", []byte(code), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// Given the page, when each example runs, then its output equals the text block after it.
func TestPageExamplesPrintTheShownOutput(t *testing.T) {
	if _, err := exec.LookPath("go"); err != nil {
		t.Skip("no go command")
	}
	source, examples := pageExamples(t)
	if len(examples) < 29 {
		t.Fatalf("README.md: %d examples, want at least 29", len(examples))
	}
	var program []string
	program = append(program, "package main\n\nimport (\n\t\"fmt\"\n\n\tsampling \"ricemath.com/sampling\"\n)\n\n" + source + "\n")
	var wants []string
	count := 0
	for _, ex := range examples {
		if strings.HasPrefix(ex.code, "package main") {
			if got := runPageProgram(t, ex.code+"\n"); got != ex.want {
				t.Errorf("README.md program output:\ngot  %q\nwant %q", got, ex.want)
			}
			continue
		}
		program = append(program, "func example" + string(rune('A'+count/26)) + string(rune('a'+count%26)) + "() {\n" + ex.code + "\n}\n\n")
		wants = append(wants, ex.want)
		count++
	}
	program = append(program, "func main() {\n")
	for i := range wants {
		program = append(program, "\texample" + string(rune('A'+i/26)) + string(rune('a'+i%26)) + "()\n\tfmt.Println(\"=====\")\n")
	}
	program = append(program, "}\n")
	got := strings.Split(runPageProgram(t, strings.Join(program, "")), "=====\n")
	for i, want := range wants {
		if got[i] != want {
			t.Errorf("README.md example %d:\ngot  %q\nwant %q", i+1, got[i], want)
		}
	}
	// Given a changed output, the comparison must find it.
	if got[0]+"x" == wants[0] {
		t.Fatal("comparison cannot tell a changed output")
	}
}
