# {{title}}

Minimal PS4 homebrew application for the OpenOrbis toolchain. It prints one line and returns 0.

## Requirements

- OpenOrbis PS4 Toolchain, with `OO_PS4_TOOLCHAIN` exported to its root
- `clang` and `ld.lld` in `PATH`
- .NET runtime and OpenSSL 1.1 for `PkgTool.Core`

## Commands

| Command | Result |
| --- | --- |
| `make elf` | `build/app.elf` |
| `make eboot` | `build/eboot.bin` |
| `make pkg` | `build/pkg.gp4` and the installable `.pkg` in `build/` |
| `make all` | same as `make pkg` |
| `make clean` | remove `build/` and the generated `sce_sys/param.sfo` |

## sce_sys

`sce_sys/param.sfo` is generated at build time from the values in `orbis.toml`, so it is not committed.

`sce_sys/icon0.png` must stay a 512x512 24-bit PNG with no alpha channel.

`sce_sys/about/right.sprx` is an empty placeholder. Replace it with a real one before distributing the package.

## PkgTool.Core caveats

- It needs `DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1`. The Makefile exports this for you.
- It needs OpenSSL 1.1. On a system that only has OpenSSL 3, `PkgTool.Core` fails to start. Run the `pkg` target in a container or environment that provides libssl1.1.
