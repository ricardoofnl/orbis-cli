# Adding a toolchain to the registry

The default registry is `registry/registry.toml`. It is embedded into the
binary at build time, so a change there ships with the next release. Users can
also pass `--registry <path>` to load a different file, or register a third-party
manifest once:

```bash
orbis registry add my-registry ./my-registry.toml
orbis registry add my-registry https://example.com/registry.toml
```

Configured registries are merged after the built-in one. On a name collision the
built-in entry wins.

Each entry is one installable version. Entries are listed newest first: when a
user runs `orbis toolchain install <name>` without a version, the first entry
for that name wins.

## Fields

| Field | Required | Meaning |
| --- | --- | --- |
| `name` | yes | Toolchain id, also used as the directory name |
| `version` | yes | Version label, also used as the directory name |
| `kind` | no | `archive` (default) or `git` |
| `url` | yes | Release asset URL, or git remote for `kind = "git"` |
| `rev` | git only | Commit, tag, or branch to check out |
| `sha256` | archive only | Expected checksum; install refuses to unpack on mismatch |
| `archive` | archive only | `tar.gz` or `zip` |
| `strip_prefix` | no | Directory inside the archive to strip before unpacking |
| `requires` | no | Toolchains that must be installed and active first |
| `post_install` | no | Commands run inside the install dir after unpacking |

## Archive example

```toml
[[toolchain]]
name = "openorbis"
version = "v0.5.4"
url = "https://github.com/OpenOrbis/OpenOrbis-PS4-Toolchain/releases/download/v0.5.4/toolchain-llvm-18.tar.gz"
sha256 = "3c7cd5bb593ca74fa1c13fd59f3938dc0fc07985167f7275063019e63abe4526"
archive = "tar.gz"
strip_prefix = "OpenOrbis/PS4Toolchain"
```

Get the checksum from the release page or by downloading the asset once:

```bash
sha256sum toolchain-llvm-18.tar.gz
```

## Git example

Use `kind = "git"` when a project publishes no releases. Pin a full commit so
installs are reproducible.

```toml
[[toolchain]]
name = "goldhen-sdk"
version = "bcea3c7"
kind = "git"
url = "https://github.com/GoldHEN/GoldHEN_Plugins_SDK"
rev = "bcea3c7ef01dac6d7f9f49ebf9e90fe66d86f5f7"
requires = ["openorbis"]
post_install = ["make"]
```

`requires` entries are checked at install time. Their environment variables are
passed to `post_install` commands, so `make` sees `OO_PS4_TOOLCHAIN`.

## Adding a template

Templates live in `templates/<name>/` and are embedded with `include_dir!`.

1. Create the directory and the files you want to generate.
2. Use `{{project_name}}`, `{{title}}`, `{{title_id}}`, `{{content_id}}`,
   `{{version}}`, `{{app_ver}}`, `{{author}}`, and `{{year}}` where values
   should be substituted.
3. Files that contain placeholders must end in `.tpl`; the suffix is dropped
   when the project is created. Placeholders in file names are substituted too.
4. Add an entry to `TEMPLATE_INFO` in `src/scaffold.rs` with a one line
   description.
5. Add the template name to the integration test list in `tests/cli.rs`.

