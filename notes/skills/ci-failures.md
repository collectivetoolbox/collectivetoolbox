# CI Failures

- **CI failures** - Logs are in ci-logs/ folder. Gate completion of requests to resolve CI failures on `./lint --quick` and `./test-quick`. Requests other than for CI/linting fixes can use narrowly scoped tests and linting. Don't run lints or tests when only Markdown files are changed. Requests to fix or check lints and tests refer to the first of those and both of those commands, respectively, and resolving issues.
