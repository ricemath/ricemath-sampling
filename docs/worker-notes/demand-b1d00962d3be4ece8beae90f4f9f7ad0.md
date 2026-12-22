Read PLAN.md, AGENTS.md and the reported Maven metadata checker findings.
Keep this attempt limited to the checker lint fixes and existing packaging validation.
Reduce validate complexity, use the explicit regex flag, and handle a missing Cargo version.
Run the focused checks and the declared project gate without network access or publication.
Reproduced both Ruff findings and a failing Node regression for a missing Cargo version; extracted license validation and checked the regex match before indexing it.
