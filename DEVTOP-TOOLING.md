# DevTop developer tooling

Run `devtop help` for the complete command list.

## Project and workflow tools

- `devtop doctor [path]` checks common manifests, scripts, lockfiles, environment templates, and basic secret-hygiene indicators. Read-only.
- `devtop graph [path]` prints a manifest-based project map; it does not trace runtime traffic.
- `devtop watch -- npm test` reruns a command when the project file fingerprint changes.
- `devtop worktree list`, `devtop worktree add <path> <branch>`, `devtop worktree remove <path>`.
- `devtop build` and `devtop test` detect npm/pnpm/yarn scripts or Cargo tasks. An explicit command can be supplied.
- `devtop deps [path]` delegates dependency-tree inspection to the detected package manager.
- `devtop task list` and `devtop task run <name>` execute configured task workflows from `.devtop.toml`, including ordered dependencies, per-task directories and environment overrides. Tasks run only when explicitly invoked and stop on first failure.
- `devtop workspace` compares environment variable names without printing values.

## Monitoring and diagnostics

- `devtop resources` displays system memory/CPU and top processes.
- `devtop health <url...>` checks HTTP endpoints once.
- `devtop monitor <url...>` repeats HTTP checks every five seconds until Ctrl+C.
- `devtop db <host:port...>` checks TCP reachability of database endpoints. It does not authenticate or issue database queries.
- `devtop errors [path]` scans local .log files for error markers without printing log message contents.
- `devtop dns <hostname>` resolves host addresses.
- `devtop cert <hostname>` inspects TLS certificate metadata using OpenSSL.
- `devtop api <method> <url> [body]` sends an HTTP request and prints response headers/body (body display is truncated).
- `devtop cache` lists common package-cache locations; it does not delete them.

## Plugins

- `devtop plugin list` discovers local plugin manifests.
- `devtop plugin run <name> [args...]` explicitly launches a plugin executable. Plugins are not sandboxed; only run code you trust.
- See [PLUGIN-SDK.md](docs/PLUGIN-SDK.md) for the experimental manifest contract.

## Boundaries

These features are local utilities. Team workspaces, signed plugin distribution, hosted deployment integrations, durable scheduled automation, remote worker control, and cross-machine observability require a secure service/control plane and are not delivered by these local commands.
