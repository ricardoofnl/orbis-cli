# {{title}}

Minimal PS5 payload. It prints one line and returns 0.

## Requirements

- PS5 payload SDK, with `PS5_PAYLOAD_SDK` exported to its root

## Commands

| Command | Result |
| --- | --- |
| `make elf` | `build/hello.elf` |
| `make all` | same as `make elf` |
| `make clean` | remove `build/` |

The output is a raw ELF payload, not a package. Send it to the console over TCP on port 9021 with your usual payload sender.
