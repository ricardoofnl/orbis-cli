# {{title}} patches

GoldHEN patch scaffold for title `{{title_id}}`.

## Install

Copy `{{title_id}}.xml` to `/data/GoldHEN/patches/xml/` on the console. GoldHEN lists the
patches in its patch menu while the game is running.

## Edit

`Metadata` describes the patch set: `Title`, `Name`, `Author`, `PatchVer`, `AppVer` and
`AppElf` (usually `eboot.bin`). `AppVer` must match the game version you tested against.

Each `Line` in `PatchList` is one patch:

- `Type`: `bytes32` for a 4 byte write, `bytes16` for 2 bytes, `bytes8` for 1 byte
- `Address`: offset inside the ELF, hex
- `Value`: bytes to write, hex

The example line writes `0x0` at `0x0`. Replace both with real values from your own dumps.

Copyright (c) {{year}} {{author}}
