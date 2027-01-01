I read PLAN.md and inspected all four pinned-base gate scripts.
Their tool checks appear before any language-specific command, so I will change those checks in place.
Next I will add an isolated-PATH gate step and verify the focused behavior and requested search.
The focused isolated-PATH step passed, confirming all four scripts exit 1 and name the missing tool.
The SKIPPED and old "nothing was tested" searches are clean; next I am reviewing only the final diff.
