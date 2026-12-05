# orbis-cli

The Swiss Army Knife for PS4 & PS5 homebrew development.

One binary that replaces the pile of manual steps behind a typical homebrew
build: install the toolchain, scaffold a project, build an ELF or a `.pkg`,
validate the result, and push a payload to your own console.

> Status: early development. Milestone 1 (skeleton, `doctor`, `env`) is done.
> Commands listed under "Planned" are not implemented yet.

## Why

Setting up PS4/PS5 homebrew tooling means reading several repos, downloading
archives by hand, exporting environment variables, and remembering the order of
`clang` -> `ld.lld` -> `create-fself` -> `create-gp4` -> `PkgTool`. `orbis` turns
that into a handful of commands with clear errors.

## Install

Not published yet. Build from source:

```bash
cargo install --path .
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

State lives in `~/.orbis`:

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

Planned:

```text
orbis toolchain list|install|update|remove|use
orbis new <name> --template <kind> [--platform ps4|ps5]
orbis build [elf|eboot|pkg] [--release]
orbis sfo new|edit|dump
orbis validate
orbis send <file> --ip <ip> --port <port>
orbis completions <shell>
orbis self-update
```

## Legal

`orbis` only installs community, open-source toolchains: OpenOrbis PS4
Toolchain, ps5-payload-sdk, and the GoldHEN Plugins SDK. It does not download,
bundle, or mirror Sony's official SDK, firmware, games, keys, or any other
copyrighted material, and it contains no piracy, license-bypass, or
exploit-hosting features.

## License

MIT. See [LICENSE](LICENSE).
