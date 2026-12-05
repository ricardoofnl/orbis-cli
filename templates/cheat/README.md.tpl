# {{title}} cheats

GoldHEN cheat scaffold for title `{{title_id}}` version `{{version}}`.

## Files

- `{{title_id}}_{{version}}.json`: GoldHEN JSON cheat format, used by the GoldHEN cheat menu
- `{{title_id}}_{{version}}.shn`: SHN (XML) format, used by trainers and older tools

Both files describe the same cheats. Keep them in sync or delete the format you do not need.

## Install

Copy the files to the console:

- JSON: `/data/GoldHEN/cheats/json/`
- SHN: `/data/GoldHEN/cheats/shn/`

Keep the `{titleid}_{version}` file names, GoldHEN matches them against the running game.

## Edit

Each mod needs a `name`, `type` (`checkbox`) and one or more memory entries with `offset`,
`on` and `off`. In JSON the bytes are space separated (`90 90 90 90`), in SHN they are
dash separated (`90-90-90-90`).

The example mod uses a placeholder offset (`0x1F2A3B4`). Replace it with an address found
in your own dumps; the offsets in this scaffold do not patch anything real.

Copyright (c) {{year}} {{author}}
