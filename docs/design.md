# orbis-cli design

## Intent

A single cross-platform binary for PS4/PS5 homebrew development: install the
community toolchains, scaffold projects, build artifacts, and validate them.
Scope is deliberately narrow: PS4/PS5 homebrew only.

## Goals

- Zero friction: install to first `.pkg` in under five minutes.
- Modular: new toolchains and templates are registry entries, not core changes.
- Consistent behavior on Linux, macOS, and Windows.
- Actionable errors and clean output.

## Non-goals

- Sony's official SDK, firmware, keys, games, or any copyrighted material.
- Piracy, license bypass, or exploit hosting.
- Non-PlayStation platforms.

## Architecture

```text
src/
  main.rs        entry point, tracing, exit codes
  cli.rs         clap derive tree
  config.rs      ~/.orbis/config.toml and project orbis.toml
  platform.rs    OS/arch detection, toolchain paths, env var names
  error.rs       Result alias
  commands/      one module per command
  registry/      manifest parsing and version resolution   (M2)
  download/      http, checksum, extract                   (M2)
  sfo/           param.sfo parser and writer               (M5)
  templates/     embedded project templates                (M4)
registry/
  registry.toml  default toolchain manifest                (M2)
```

State lives in `~/.orbis/`:

```text
~/.orbis/
  config.toml                     [active] name = version
  toolchains/<name>/<version>/    unpacked toolchain root
```

## Verified toolchain facts

Checked against the official repos on 2026-12-05. Anything unverified is
marked TODO rather than guessed.

### OpenOrbis PS4 Toolchain

- Repo: `OpenOrbis/OpenOrbis-PS4-Toolchain`, GPL-3.0.
- Latest: `v0.5.4`, asset `toolchain-llvm-18.tar.gz` (158,688,666 bytes).
  The tarball contains `bin/linux`, `bin/macos`, `bin/windows`, so one asset
  serves every OS. v0.5.3 is the last release with separate LLVM variants.
- Archive top-level directory: `OpenOrbis/PS4Toolchain/`.
- Env var: `OO_PS4_TOOLCHAIN` points at the directory containing `bin/`,
  `include/`, `lib/`.
- Build flow:
  ```bash
  clang --target=x86_64-pc-freebsd12-elf -fPIC -funwind-tables -c \
    -isysroot "$OO_PS4_TOOLCHAIN" -isystem "$OO_PS4_TOOLCHAIN/include" -o main.o main.c
  ld.lld main.o -o app.elf -m elf_x86_64 -pie --script "$OO_PS4_TOOLCHAIN/link.x" \
    --eh-frame-hdr -L"$OO_PS4_TOOLCHAIN/lib" -lc -lkernel -lc++ \
    "$OO_PS4_TOOLCHAIN/lib/crt1.o"
  "$OO_PS4_TOOLCHAIN/bin/linux/create-fself" -in=app.elf -out=app.oelf \
    --eboot eboot.bin --paid 0x3800000000000011
  "$OO_PS4_TOOLCHAIN/bin/linux/create-gp4" -out pkg.gp4 \
    --content-id=IV0000-BREW00083_00-HELLOWORLD000000 \
    --files "eboot.bin sce_sys/about/right.sprx sce_sys/param.sfo sce_sys/icon0.png \
             sce_module/libc.prx sce_module/libSceFios2.prx"
  "$OO_PS4_TOOLCHAIN/bin/linux/PkgTool.Core" pkg_build pkg.gp4 .
  ```
- `PkgTool.Core` also provides `sfo_new`, `sfo_setentry`, `sfo_listentries`.
- Required `sce_sys/`: `param.sfo`, `icon0.png` (512x512, 24-bit, no alpha),
  `about/right.sprx`.
- TODO: the archive was not downloaded; layout comes from the CI `tar`
  transform in `.github/workflows/toolchain.yml`.

### ps5-payload-sdk

- Repo: `ps5-payload-dev/sdk` (not `ps5-payload-sdk`), GPLv3+ except
  `include/freebsd` (BSD).
- Latest: `v0.50`, asset `ps5-payload-sdk.zip` (8,839,112 bytes),
  sha256 `2993a69e52fea04a32bf1753318fc60b3f918ab635bdf946870e7d1849557bb2`.
- One archive for every host OS and CPU; Windows helpers live in `win/`.
- Archive top-level directory: `ps5-payload-sdk/`.
- Env var: `PS5_PAYLOAD_SDK` points at the extracted root.
- Build is one step: `prospero-clang` compiles and links the final `.elf`.
  Requires host `clang-18`/`lld-18` and `llvm-config`.
- Deploy: raw TCP push of the ELF to elfldr/websrv on port 9021.

### GoldHEN Plugins SDK

- Repo: `GoldHEN/GoldHEN_Plugins_SDK`, MIT. No releases and no tags, so it
  must be cloned and built from source.
- Requires OpenOrbis plus LLVM 10+.
- `make` builds `libGoldHEN_Hook.a`; `make install` copies headers to
  `$OO_PS4_TOOLCHAIN/include/GoldHEN` and the library to `$OO_PS4_TOOLCHAIN/lib`.
- Env vars: `OO_PS4_TOOLCHAIN` and `GOLDHEN_SDK`.
- Plugin exports (confirmed from the official plugin template):
  `g_pluginName`, `g_pluginDesc`, `g_pluginAuth`, `g_pluginVersion`,
  `plugin_load(argc, argv)`, `plugin_unload(argc, argv)`.
  There is no `plugin_start`/`plugin_stop`.
- Artifact is `<plugin>.prx`; console path `/data/GoldHEN/plugins/`.

### Cheat file format

- Paths: `/data/GoldHEN/cheats/json/`, `/shn/`, `/mc4/`.
- Name: `{titleid}_{version}.{ext}`, e.g. `CUSA001234_01.01.json`.
  Non-`eboot.bin` processes append `_{process}`.
- JSON keys: `name`, `id`, `version`, `process`, `mods[]`, `credits[]`.
  Each mod: `name`, `type` (`checkbox`), `memory[]` with `offset`, `on`, `off`.
  The key is `mods`, not `cheats`.
- `.shn` is XML (`<Trainer>` / `<Cheat>` / `<Cheatline>`).
- `.mc4` has no published spec. TODO.

### Patch file format

- Path: `/data/GoldHEN/patches/xml/`, name `{TitleID}.xml`.
- Structure: `<Patch><Metadata ...><PatchList><Line .../></PatchList></Metadata></Patch>`.
- `<Line>` attributes: `Type`, `Address`, `Value`, optional `Offset` for masks.
- Types: `byte`, `bytes16`, `bytes32`, `bytes64`, `bytes`, `float32`,
  `float64`, `utf8`, `utf16`, `mask`, `mask_jump32`.
- `<TitleID>` is distribution metadata only; the console parser ignores it.

### param.sfo

- Header: `\0PSF`, version `0x101`, key table offset, data table offset,
  entry count (all LE u32). Header is 0x14 bytes.
- Entry: `keyOffset` u16, `format` u16, `len` u32, `maxLen` u32,
  `dataOffset` u32.
- Formats: `0x0204` UTF-8 null-terminated, `0x0404` u32 LE, `0x0004` UTF-8
  special (no terminator).
- Keys are sorted alphabetically; data table starts 4-byte aligned.
- Required for a game app: `APP_TYPE`, `APP_VER`, `ATTRIBUTE`, `CATEGORY`,
  `CONTENT_ID`, `DOWNLOAD_DATA_SIZE`, `SYSTEM_VER`, `TITLE`, `TITLE_ID`,
  `VERSION`.
- `TITLE_ID` is 9 chars, `CONTENT_ID` is 36 chars
  (`UP0000-CUSA00000_00-0000000000000000`), versions are `NN.NN`.
- TODO: `SYSTEM_VER` bit packing is unconfirmed; write `0` until a real dump
  is checked.

## Decisions

- **Registry is TOML.** Matches `orbis.toml` and avoids a JSON dependency for
  the manifest. `--registry` overrides the built-in one.
- **GoldHEN SDK installs from git.** No releases exist, so the registry entry
  uses a pinned commit and a post-install `make`.
- **One asset per toolchain where possible.** OpenOrbis and ps5-payload-sdk
  both ship multi-OS archives, so no per-OS URL matrix is needed.
- **Checksums are mandatory.** A registry entry without a sha256 is rejected.
- **`send` is TCP-only.** PS5 elfldr listens on 9021; GoldHEN BinLoader on
  9090. No exploit logic, just a file push to an address the user provides.
- **Templates are embedded.** `include_dir!` bakes `templates/` into the binary,
  so a single static binary can scaffold without a data directory. Placeholders
  are plain `{{name}}` replacement, not a template language.
- **The GoldHEN plugin template vendors the SDK source.** The SDK README asks
  projects to build the SDK together with the plugin, so `orbis new` copies the
  installed `goldhen-sdk` checkout into `vendor/goldhen-sdk` and `orbis build`
  runs `make` there before linking.
- **`send` is a plain TCP write.** It resolves the host, connects with a 10s
  timeout, writes the file, and stops. No framing, no exploit logic; the
  receiver decides what to do with the bytes.
- **Third-party registries are merged, not loaded as code.** A registry is a
  TOML file, local or over HTTP. Configured entries are appended after the
  built-in ones, so the built-in toolchains always win a name collision.
- **PS5 `.pkg` is out of scope.** An installable PS5 package needs fake signing
  and tooling outside the supported open-source SDKs. PS5 builds stop at a raw
  ELF payload, which is what elfldr consumes.

## Known issues

- `PkgTool.Core` is a self-contained .NET binary. On distributions without ICU
  it aborts unless `DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1` is set. `orbis
  build` will set it automatically.
- `PkgTool.Core pkg_build` links against OpenSSL 1.1. On systems that only ship
  OpenSSL 3+ (for example Arch) it fails with `No usable version of libssl was
  found`. `orbis doctor` should detect this and point at `openssl-1.1`; until
  then the workaround is installing that package.
- Both issues were reproduced while validating the OpenOrbis install: compile,
  link, and `create-fself` succeed; `pkg_build` is the step that fails.
- Verified after M3: `ps5-payload-sdk` builds `samples/hello_world` into a
  112 KB ELF, and the GoldHEN SDK builds `libGoldHEN_Hook.a` plus
  `build/crtprx.o` against the installed OpenOrbis toolchain.
- Verified after M5: the generated `param.sfo` is accepted by LibOrbisPkg's own
  `sfo_listentries`; the PS4 template builds ELF and `eboot.bin`; the PS5
  template builds a 112 KB ELF; the plugin template builds a 52 KB `.prx`.
- `orbis self-update` is implemented but unverified: the project has no
  published releases yet, so the command reports that and exits non-zero.

## Milestones

1. Skeleton, clap, config, platform detection, `doctor`, `env`. Done.
2. Registry, download/verify/extract, `toolchain` commands for OpenOrbis. Done.
3. ps5-payload-sdk and GoldHEN SDK entries, `env` coverage. Done.
4. Templates and `new`. Done.
5. SFO writer and `build elf|eboot|pkg`. Done.
6. `validate`, completions, self-update, CI, full docs. Done.
7. Optional: `send`, third-party registry plugins. Done.
