## 1. Core

- [x] 1.1 `src/forge.rs`: remote URL to web base, host kind (config `[forges]` first, then the host-name guess), compare URL per kind, branch percent-encoding, with unit tests
- [x] 1.2 `forges` table in `Config` (`config show`, template, `config.example.toml`)
- [x] 1.3 Default base per repository: local origin/HEAD, else origin's HEAD from the same `ls-remote --symref`, else main, else master
- [x] 1.4 `src/ui/browser.rs`: `JEF_BROWSER`, else `open` / `xdg-open` / `rundll32 url.dll,FileProtocolHandler`, argv only

## 2. Command

- [x] 2.1 `Compare` in `src/cli.rs` (default jobs: CPUs) and dispatch
- [x] 2.2 `src/commands/compare.rs`: base resolution, one `ls-remote` per repository, skip reasons, open or print, summary, exit codes
- [x] 2.3 `tests/compare.rs`

## 3. Docs

- [x] 3.1 README (commands table, `### compare`, `forges`, `JEF_BROWSER`), CHANGELOG, `skills/jef/SKILL.md`
