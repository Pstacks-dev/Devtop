# DevTop local plugin contract (experimental)

DevTop plugins are local executables described by a TOML manifest. No plugin is downloaded or run automatically.

## Layout

```text
.devtop/
  plugins/
    hello/
      plugin.toml
      hello.cmd       # Windows example
      hello.sh        # macOS/Linux example
```

## Manifest

```toml
[plugin]
name = "hello"
version = "0.1.0"
description = "Example local extension"
command = "hello.cmd"
args = ["--from-devtop"]
```

Use a platform-appropriate executable in `command`. Relative commands are resolved from the plugin directory. Extra arguments supplied to `devtop plugin run hello ...` are appended after manifest arguments.

## Commands

- `devtop plugin list` reads and displays local plugin metadata.
- `devtop plugin run <name> [args...]` explicitly launches the configured executable.

Only install plugins you trust. A plugin runs with the current user's permissions and can read or modify files accessible to that account. DevTop does not sandbox plugin processes. The manifest format is experimental and may change before a stable SDK/marketplace is released.

## Current limits

This is a local plugin loader, not a public registry, signed package manager, permission sandbox, or cross-machine plugin distribution service. Those require package signing, trust/review workflows, compatibility policy, and a maintained distribution backend.
