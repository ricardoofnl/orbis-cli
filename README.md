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
`clang` → `ld.lld` → `create-fself` → `create-gp4` → `PkgTool`. `orbis` turns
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
