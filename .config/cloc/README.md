# `cloc` Configuration for StageL, StageR, and EM3

`.config/cloc/lang-def.txt` adds `cloc` language definitions for the custom languages in this repository:

| Language | Extension | Comment Syntax |
| --- | --- | --- |
| `EM3` | `.em3` | `// ...`, `/* ... */`, start-of-line `: ...`, start-of-line `# ...` (excluding `#!` shebang) |
| `StageL` | `.stagel` | `# ...` |
| `StageL Intermediate` | `.sli` | Start-of-line `: ...` |
| `StageL 3` | `.sl3` | Start-of-line `: ...` |
| `StageL 3 Intermediate` | `.sli3` | Start-of-line `: ...` |
| `StageR 3` | `.sr3` | Start-of-line `: ...` |
| `StageR 3 Intermediate` | `.sri3` | Start-of-line `: ...` |

## Prerequisites

Install `cloc` (already included in `scripts/apt-install-dev-tools`):

```bash
./scripts/apt-install-dev-tools
```

Or on other platforms via your package manager (e.g. `sudo apt install cloc` or `brew install cloc`).

## Usage

### Per-command (no installation needed)

Pass `--read-lang-def=.config/cloc/lang-def.txt` from the repository root:

```bash
cloc --read-lang-def=.config/cloc/lang-def.txt src/
```

### Install as default for `cloc`

`cloc` reads default CLI options from `~/.config/cloc/options.txt` (or `$XDG_CONFIG_HOME/cloc/options.txt` if `XDG_CONFIG_HOME` is set). To enable these definitions automatically for all `cloc` invocations:

```bash
mkdir -p "${XDG_CONFIG_HOME:-$HOME/.config}/cloc"
echo "--read-lang-def=$(pwd)/.config/cloc/lang-def.txt" >> "${XDG_CONFIG_HOME:-$HOME/.config}/cloc/options.txt"
```

Afterwards, plain `cloc` commands work without extra flags:

```bash
cloc src/
```

> **Note:** Because the extensions above do not conflict with `cloc`'s built-in languages, `--read-lang-def` merges them with all built-in definitions (Rust, TypeScript, WebAssembly, etc.). Use `--force-lang-def` only if you intentionally want to replace `cloc`'s built-in definitions.
