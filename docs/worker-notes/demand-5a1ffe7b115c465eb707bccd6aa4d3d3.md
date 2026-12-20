Apply only the requested 0.1.2 release metadata, notes, and publish-guard edits.
The base still declares 0.1.1; retain all unrelated implementation and historical text.
First extend the existing README release test and confirm it fails, then apply the listed edits.
Run focused checks and the declared repository gate; record any environment blockers.
The new README release assertion failed on 0.1.1 as expected; all requested replacements matched their source text and were applied in 33 listed files. Focused README tests and the full gate are now running.
