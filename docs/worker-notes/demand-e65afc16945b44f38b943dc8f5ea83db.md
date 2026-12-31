I will inspect repository instructions, existing page conventions, and the runnable documentation tests.
I will write the worked examples page and add its link in README in the authorized location.
I will align examples with existing APIs and deterministic output checks, then run focused checks only.
The focused convention is Rust copy-and-match tests plus Python Markdown block execution from python/tests/test_readme.py.
Next I am adding three deterministic examples from uniform, Bernoulli, and alias sampling.
The Rust test and page checks pass; direct Python execution first failed because the local C shared library is not built.
Next I will build that local target and run the focused Python test, then inspect the diff and record the final checks.
The Python examples now run locally; the API returns a Python integer for the exact ratio, so the page normalizes it to the Rust boolean text.
I am running the focused Python check and Rust formatting/test checks, then I will review the final change list.
Focused checks pass: Rust example tests, Python output test, formatting, clippy, page checks, user-text check, and diff whitespace check.
The full gate is intentionally left for the factory because this session instruction prohibits running its long command; I am recording the final review now.
