# {{project_name}}

GoldHEN plugin scaffold.

## Layout

- `source/main.c`: plugin entry points
- `include/plugin_common.h`: attribute macros and console paths
- `vendor/goldhen-sdk/`: GoldHEN SDK, copied here by orbis-cli before the first build

## Build

Needs `clang`, `ld.lld`, `llvm-ar`, `create-fself` and `OO_PS4_TOOLCHAIN` pointing at the
OpenOrbis toolchain. `create-fself` is read from `bin/linux` or `bin/macos`, picked by `uname -s`.

```
export OO_PS4_TOOLCHAIN=/path/to/OpenOrbis/PS4Toolchain
make
```

`make` builds the vendored SDK first, then the plugin. `make sdk` builds only the SDK,
`make prx` builds only the plugin, `make clean` removes `build/` and the SDK build output.
Run `make clean` after changing files in `vendor/goldhen-sdk/`.

## Install

Copy `build/plugin.prx` to `/data/GoldHEN/plugins/{{project_name}}.prx` on the console,
add it to `/data/GoldHEN/plugins.ini`, then reboot or reload plugins.

## Edit

`g_pluginName`, `g_pluginDesc`, `g_pluginAuth` and `g_pluginVersion` identify the plugin.
Put your code in `plugin_load` and `plugin_unload`; both return 0 on success.

Copyright (c) {{year}} {{author}}
