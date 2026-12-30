# Release workflows run to their end

- `cpan.yml`: each job that calls `cpanm` first installs it (`Install cpanm` step) and sets PERL5LIB and PATH for `~/perl5`.
- `maven.yml`: each job that uses Java has a `actions/setup-java` step (temurin 25) and uses only its `JAVA_HOME`; the names of the runner images with an architecture are removed.
- `release.yml`, `npm.yml`, `wheels.yml`, `nuget.yml` were read: no missing program, variable, folder or library was found; no change.
- `tests/workflows_check.rs` checks these rules; it passes with a message when `.github/` is not there.
