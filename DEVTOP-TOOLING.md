# DevTop developer tooling

The CLI includes a set of local project-inspection and workflow commands. Run `devtop help` for the complete command list.

## Project diagnostics

- `devtop doctor [path]` checks common project manifests, scripts, lockfiles, environment templates, and basic secret-hygiene indicators. It is read-only.
- `devtop graph [path]` prints a manifest-based project map. It does not trace live network traffic or infer runtime dependencies.
- `devtop workspace` compares environment variable names without printing values.

## Development workflow

- `devtop watch -- npm test` reruns a command when the project file fingerprint changes. It uses a lightweight polling watcher and ignores common generated directories.
- `devtop worktree list`
- `devtop worktree add ../feature-dir feature-branch`
- `devtop worktree remove ../feature-dir`
- `devtop build` and `devtop test` detect npm/pnpm/yarn scripts or Cargo tasks. An explicit program and arguments can be supplied instead.
- `devtop deps [path]` displays the top-level package tree using the project's package manager.

## Network and local tooling

- `devtop dns example.com` resolves host addresses.
- `devtop cert example.com` displays TLS certificate subject, issuer, and validity dates using OpenSSL.
- `devtop cache` lists common package-cache locations. It does not delete caches.

## Current boundaries

These commands are local CLI utilities, not a complete distributed control plane. The project graph is manifest-based; the watcher polls file metadata; dependency inspection delegates to the installed package manager; TLS inspection requires OpenSSL. Team workspaces, a third-party plugin marketplace/SDK, deployment-provider integrations, and remote worker execution require separate authentication, protocol, permission, and security designs and are not included in this tranche.
