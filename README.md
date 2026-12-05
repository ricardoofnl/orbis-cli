# orbis-cli

The Swiss Army Knife for PS4 & PS5 homebrew development.

Repository: https://github.com/ricardoofnl/orbis-cli

One binary that replaces the pile of manual steps behind a typical homebrew
build: install the toolchain, scaffold a project, build an ELF or a `.pkg`,
validate the result, and push a payload to your own console.

> Status: beta (0.1.0). All planned milestones are implemented: toolchain
> installs, project templates, builds, SFO editing, validation, and sending to a
> console. The CLI surface and the registry format may still change before 1.0.

## Why

Setting up PS4/PS5 homebrew tooling means reading several repos, downloading
archives by hand, exporting environment variables, and remembering the order of
`clang` -> `ld.lld` -> `create-fself` -> `create-gp4` -> `PkgTool`. `orbis` turns
that into a handful of commands with clear errors.

## Install

Download `orbiscli-<target>.zip` from the latest release, unzip it, and put the
`orbiscli` binary on your `PATH`.

Or build from source:

```bash
cargo install --path .
```

macOS marks downloaded binaries as quarantined. If Gatekeeper refuses to run it:

```bash
xattr -d com.apple.quarantine ./orbiscli
```

## Quickstart

```bash
orbis toolchain install all
orbis new hello --template ps4-homebrew-hello --title-id CUSA12345
cd hello
orbis build
```

## Commands

Implemented:

| Command | What it does |
| --- | --- |
| `orbis doctor` | Checks platform, config, active toolchains, and build dependencies |
| `orbis env [--shell bash\|zsh\|fish\|powershell]` | Prints environment variables for the active toolchains |
| `orbis toolchain list` | Lists registry entries with install and active state |
| `orbis toolchain install <name>[@version]\|all` | Downloads, verifies, and unpacks a toolchain |
| `orbis toolchain install <name> --from-file <path>` | Installs from a local archive |
| `orbis toolchain update [name]` | Installs the newest version and activates it |
| `orbis toolchain use <name>@<version>` | Switches the active version |
| `orbis toolchain remove <name>[@version]` | Deletes installed versions |
| `orbis template list` | Lists project templates |
| `orbis new <name> --template <kind>` | Creates a project from a template |
| `orbis build [elf\|eboot\|pkg\|prx] [--release]` | Builds the project in the current directory |
| `orbis sfo dump <file>` | Prints every key in a `param.sfo` |
| `orbis sfo new <file> --title ...` | Creates a minimal game `param.sfo` |
| `orbis sfo edit <file> <key> <value> [--int]` | Sets one key in a `param.sfo` |
| `orbis validate` | Checks `orbis.toml`, `sce_sys`, and cheat or patch files |
| `orbis completions <shell>` | Prints shell completions |
| `orbis self-update` | Updates the binary from the latest GitHub release |
| `orbis send <file> --ip <ip> [--port 9021]` | Sends a file to your console over TCP |
| `orbis registry list` | Lists built-in and configured registries |
| `orbis registry add <name> <path-or-url>` | Adds a third-party registry |
| `orbis registry remove <name>` | Removes a configured registry |

### Templates

| Template | Output |
| --- | --- |
| `ps4-homebrew-hello` | OpenOrbis app: ELF, `eboot.bin`, `.pkg` |
| `ps5-payload-hello` | ps5-payload-sdk payload: raw ELF |
| `goldhen-plugin` | GoldHEN plugin with the SDK source vendored into `vendor/goldhen-sdk` |
| `cheat` | GoldHEN cheat in `.json` and `.shn` form |
| `patch` | GoldHEN patch XML |

`orbis new` writes `orbis.toml`, a `Makefile`, and a `README.md` into every
project. `orbis build` reads `orbis.toml`, so the Makefile is optional.

State lives in `~/.orbis`. Set `ORBIS_HOME` to point somewhere else:

```text
~/.orbis/
  config.toml                     active versions
  cache/                          downloaded archives
  toolchains/<name>/<version>/    unpacked toolchains
```

The built-in registry is `registry/registry.toml`. Point `--registry <path>` at
your own file to override it. Entries are either release archives (checksum
verified) or git repositories pinned to a commit. The GoldHEN SDK has no
releases, so it is cloned at a pinned commit and built with `make`; OpenOrbis
must be installed and active first.

### PS4 packaging

`orbis build pkg` writes `sce_sys/param.sfo` with the native SFO writer, then
runs `create-gp4` and `PkgTool.Core`. `PkgTool.Core` needs OpenSSL 1.1. On
systems that only ship OpenSSL 3 or 4 the command stops with an actionable
error; install `openssl-1.1` or use `orbis build eboot`.

### PS5 packaging

PS5 payloads are raw ELF files pushed to an ELF loader on port 9021. There is no
`pkg` step for them. Building an installable PS5 package needs fake signing and
tools that are not part of the open-source SDKs this project supports, so
`orbis` deliberately does not do it.

### Sending to a console

`orbis send` pushes a file over plain TCP. Use port 9021 for elfldr and 9090 for
GoldHEN BinLoader. The console must already be listening; `orbis` does not
exploit or jailbreak anything.

### Third-party registries

`orbis registry add <name> <path-or-url>` stores an extra manifest in
`~/.orbis/config.toml`. Entries from configured registries are merged after the
built-in ones, so a third party can add new toolchains without forking.

## Docs

- [docs/design.md](docs/design.md): architecture and verified toolchain facts
- [docs/registry.md](docs/registry.md): adding toolchains and templates
- [CONTRIBUTING.md](CONTRIBUTING.md): development setup and rules

## Legal

`orbis` only installs community, open-source toolchains: OpenOrbis PS4
Toolchain, ps5-payload-sdk, and the GoldHEN Plugins SDK. It does not download,
bundle, or mirror Sony's official SDK, firmware, games, keys, or any other
copyrighted material, and it contains no piracy, license-bypass, or
exploit-hosting features.

## License

GNU General Public License v3.0 only. See [LICENSE](LICENSE).
