import { Navbar } from '@/components/Navbar';
import { InstallTabs } from '@/components/InstallTabs';

const SHORTCUTS = [
  { key: '1 – 5 / Tab', scope: 'Global', desc: 'Switch between Ports, Docker, Proxy, Workspace, and Network tabs' },
  { key: 'j / k / ↑ / ↓', scope: 'Global', desc: 'Move selection down or up (Vim-style navigation)' },
  { key: '/', scope: 'Global', desc: 'Open live fuzzy filter for ports, projects, or containers' },
  { key: 'l / Enter', scope: 'Global', desc: 'Toggle bottom split-pane live log tailer for selected item' },
  { key: 'R', scope: 'Global', desc: 'Force immediate refresh of ports and Docker state' },
  { key: 'q / Ctrl+C', scope: 'Global', desc: 'Cleanly exit DevTop and restore terminal state' },
  { key: 'r', scope: 'Ports', desc: 'Restart process in-place (captures cmd, args, env, cwd)' },
  { key: 'x / X', scope: 'Ports', desc: 'Kill selected process (x = SIGTERM, X = SIGKILL)' },
  { key: 's / r', scope: 'Docker', desc: 'Start/Stop toggle (s) or Restart (r) selected container' },
  { key: 'p', scope: 'Proxy', desc: 'Replay captured HTTP request against upstream target' },
  { key: 'd', scope: 'Workspace', desc: 'Delete selected build cache directory or dangling image' },
];

const TOML_FIELDS = [
  { section: '[workspace]', key: 'name / root', desc: 'Workspace display name and root directory for Git, .env, and cache scanning.' },
  { section: '[[docker]]', key: 'name / container', desc: 'Existing Docker container name or Compose service to start/stop with the stack.' },
  { section: '[[services]]', key: 'name / cwd / cmd / port', desc: 'Local dev server command, working directory, expected port, and optional env_file.' },
  { section: '[[proxies]]', key: 'name / listen / upstream', desc: 'On-demand hyper HTTP reverse proxy & traffic sniffer binding.' },
];

const TOML_EXAMPLE = `# .devtop.toml — Place in your project root
[workspace]
name = "kestrel-stack"
root = "."

[[docker]]
name = "postgres"
container = "kestrel-postgres"

[[docker]]
name = "redis"
container = "kestrel-redis"

[[services]]
name = "api"
cwd = "./services/api"
cmd = "cargo run --bin kestrel-api"
port = 8080
env_file = ".env"

[[services]]
name = "web"
cwd = "./apps/web"
cmd = "pnpm dev"
port = 3000

[[proxies]]
name = "api-sniffer"
listen = "127.0.0.1:9000"
upstream = "http://127.0.0.1:8080"`;

export default function DocsPage() {
  return (
    <div className="min-h-screen bg-[#F6F4EF] text-[#23201C]">
      <Navbar />

      <div className="mx-auto grid max-w-6xl grid-cols-1 gap-10 px-4 py-12 sm:px-6 lg:grid-cols-[230px_1fr]">
        {/* Sidebar */}
        <aside className="hidden lg:block">
          <div className="sticky top-24 space-y-1 border-l border-[#D6D0C4] pl-3 font-mono text-xs">
            <p className="mb-3 text-[10px] font-semibold uppercase tracking-wider text-[#787166]">
              Documentation
            </p>
            <a href="#install" className="block py-1.5 text-[#5C574F] hover:text-[#C84B31]">
              01. Installation
            </a>
            <a href="#macos-linux" className="block py-1.5 text-[#5C574F] hover:text-[#C84B31]">
              02. macOS, Linux &amp; Windows
            </a>
            <a href="#architecture" className="block py-1.5 text-[#5C574F] hover:text-[#C84B31]">
              03. Architecture Notes
            </a>
            <a href="#shortcuts" className="block py-1.5 text-[#5C574F] hover:text-[#C84B31]">
              04. Keyboard Shortcuts
            </a>
            <a href="#toml" className="block py-1.5 text-[#5C574F] hover:text-[#C84B31]">
              05. .devtop.toml Schema
            </a>
            <a href="#troubleshooting" className="block py-1.5 text-[#5C574F] hover:text-[#C84B31]">
              06. Troubleshooting
            </a>
          </div>
        </aside>

        {/* Main Content */}
        <main className="space-y-16">
          <section id="install">
            <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">GETTING STARTED</p>
            <h1
              className="mt-1 text-3xl font-bold tracking-tight text-[#23201C]"
              style={{ fontFamily: 'var(--font-display)' }}
            >
              DevTop Documentation
            </h1>
            <p className="mt-2 text-sm text-[#5C574F]">
              Install the single static binary on macOS, Linux, or Windows and launch{' '}
              <code className="font-mono font-semibold text-[#C84B31]">devtop</code> in any terminal.
            </p>
            <div className="mt-6">
              <InstallTabs />
            </div>
          </section>

          <section id="macos-linux" className="space-y-6">
            <div>
              <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">PLATFORMS</p>
              <h2
                className="mt-1 text-2xl font-bold text-[#23201C]"
                style={{ fontFamily: 'var(--font-display)' }}
              >
                macOS, Linux &amp; Windows Setup Notes
              </h2>
            </div>

            <div className="space-y-4">
              <div className="border border-[#D6D0C4] bg-white p-5">
                <h3 className="font-mono text-sm font-semibold text-[#23201C]">macOS (Apple Silicon &amp; Intel)</h3>
                <ul className="mt-3 list-disc space-y-2 pl-5 text-sm text-[#5C574F]">
                  <li>
                    <strong className="text-[#23201C]">Port Discovery:</strong> Uses{' '}
                    <code className="font-mono text-[#C84B31]">lsof -nP -iTCP -sTCP:LISTEN</code> to map
                    listening sockets to PIDs. No <code className="font-mono">sudo</code> required for your own user processes.
                  </li>
                  <li>
                    <strong className="text-[#23201C]">OrbStack / Colima / Docker Desktop:</strong> If you use
                    OrbStack or Colima, export <code className="font-mono text-[#C84B31]">DOCKER_HOST</code> if your
                    socket is non-standard (e.g. <code className="font-mono">unix://$HOME/.colima/default/docker.sock</code>).
                  </li>
                </ul>
              </div>

              <div className="border border-[#D6D0C4] bg-white p-5">
                <h3 className="font-mono text-sm font-semibold text-[#23201C]">Linux (Ubuntu, Arch, Fedora, NixOS)</h3>
                <ul className="mt-3 list-disc space-y-2 pl-5 text-sm text-[#5C574F]">
                  <li>
                    <strong className="text-[#23201C]">Socket Scanner Fallback:</strong> Tries{' '}
                    <code className="font-mono text-[#C84B31]">lsof</code> first and automatically falls back to{' '}
                    <code className="font-mono text-[#C84B31]">ss -tulnp</code> (from <code className="font-mono">iproute2</code>) on minimal distros.
                  </li>
                  <li>
                    <strong className="text-[#23201C]">Docker Socket Permissions:</strong> Add your user to the{' '}
                    <code className="font-mono">docker</code> group (<code className="font-mono text-[#C84B31]">sudo usermod -aG docker $USER</code>)
                    or set <code className="font-mono text-[#C84B31]">DOCKER_HOST=unix://$XDG_RUNTIME_DIR/docker.sock</code> for Rootless Docker.
                  </li>
                  <li>
                    <strong className="text-[#23201C]">Static Binary:</strong> Official Linux releases are compiled
                    against <code className="font-mono">x86_64-unknown-linux-musl</code> and{' '}
                    <code className="font-mono">aarch64-unknown-linux-musl</code> with zero glibc version issues.
                  </li>
                </ul>
              </div>

              <div className="border border-[#D6D0C4] bg-white p-5">
                <h3 className="font-mono text-sm font-semibold text-[#23201C]">Windows (10 / 11)</h3>
                <ul className="mt-3 list-disc space-y-2 pl-5 text-sm text-[#5C574F]">
                  <li>
                    <strong className="text-[#23201C]">Recommended Terminal:</strong> Use Windows Terminal with a
                    Nerd Font or Cascadia Mono for crisp box-drawing borders and <code className="font-mono">●</code> status indicators.
                  </li>
                  <li>
                    <strong className="text-[#23201C]">Docker Engine:</strong> Connects automatically to Docker Desktop&apos;s
                    named pipe (<code className="font-mono text-[#C84B31]">//./pipe/docker_engine</code>).
                  </li>
                </ul>
              </div>
            </div>
          </section>

          <section id="architecture" className="space-y-4">
            <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">INTERNALS</p>
            <h2
              className="text-2xl font-bold text-[#23201C]"
              style={{ fontFamily: 'var(--font-display)' }}
            >
              Architecture &amp; Engineering Notes
            </h2>
            <div className="border-l-2 border-[#C84B31] bg-white p-5 text-sm leading-relaxed text-[#5C574F]">
              <p>
                <strong className="text-[#23201C]">Non-blocking 60 FPS Render Loop:</strong> All OS socket scans,{' '}
                <code className="font-mono text-[#C84B31]">sysinfo</code> process refreshes, and{' '}
                <code className="font-mono text-[#C84B31]">bollard</code> Docker API calls run on background{' '}
                <code className="font-mono">tokio</code> tasks and communicate with the UI thread over an unbounded MPSC channel.
                Keyboard input is polled every 50ms so navigation never stutters even when Docker is offline or a build cache scan is running.
              </p>
              <p className="mt-3">
                <strong className="text-[#23201C]">In-Place Process Supervision:</strong> When you press{' '}
                <code className="font-mono text-[#C84B31]">r</code> on any listening process, DevTop snapshots its{' '}
                <code className="font-mono">cmd</code>, <code className="font-mono">args</code>,{' '}
                <code className="font-mono">cwd</code>, and full <code className="font-mono">environ</code> map before sending{' '}
                <code className="font-mono">SIGTERM</code>. Once the port is released, it respawns the command as a managed child with piped{' '}
                <code className="font-mono">stdout</code>/<code className="font-mono">stderr</code> into a 1,000-line ring buffer for live log tailing.
              </p>
            </div>
          </section>

          <section id="shortcuts">
            <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">KEYBINDINGS</p>
            <h2
              className="mt-1 mb-4 text-2xl font-bold text-[#23201C]"
              style={{ fontFamily: 'var(--font-display)' }}
            >
              Keyboard Shortcuts Cheatsheet
            </h2>
            <div className="overflow-hidden border border-[#D6D0C4] bg-white">
              <table className="w-full text-left text-sm">
                <thead className="border-b border-[#D6D0C4] bg-[#ECE8DF] font-mono text-[11px] uppercase text-[#5C574F]">
                  <tr>
                    <th className="px-4 py-3">Key</th>
                    <th className="px-4 py-3">Scope</th>
                    <th className="px-4 py-3">Action</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-[#E5E0D5]">
                  {SHORTCUTS.map((s) => (
                    <tr key={`${s.scope}-${s.key}`}>
                      <td className="px-4 py-2.5 font-mono text-xs font-semibold text-[#C84B31]">{s.key}</td>
                      <td className="px-4 py-2.5 font-mono text-xs text-[#787166]">{s.scope}</td>
                      <td className="px-4 py-2.5 text-[#23201C]">{s.desc}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>

          <section id="toml" className="space-y-4">
            <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">CONFIGURATION</p>
            <h2
              className="text-2xl font-bold text-[#23201C]"
              style={{ fontFamily: 'var(--font-display)' }}
            >
              .devtop.toml Schema Reference
            </h2>
            <p className="text-sm text-[#5C574F]">
              Define your local services, Docker dependencies, and HTTP sniffer proxies in one declarative file at your repository root.
            </p>
            <div className="overflow-hidden border border-[#D6D0C4] bg-white">
              <table className="w-full text-left text-sm">
                <thead className="border-b border-[#D6D0C4] bg-[#ECE8DF] font-mono text-[11px] uppercase text-[#5C574F]">
                  <tr>
                    <th className="px-4 py-2.5">Section</th>
                    <th className="px-4 py-2.5">Keys</th>
                    <th className="px-4 py-2.5">Purpose</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-[#E5E0D5]">
                  {TOML_FIELDS.map((f) => (
                    <tr key={f.section}>
                      <td className="px-4 py-2.5 font-mono text-xs font-semibold text-[#C84B31]">{f.section}</td>
                      <td className="px-4 py-2.5 font-mono text-xs text-[#23201C]">{f.key}</td>
                      <td className="px-4 py-2.5 text-[#5C574F]">{f.desc}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <pre className="overflow-x-auto border border-[#C9C1B2] bg-[#2B2622] p-4 font-mono text-xs leading-relaxed text-[#F5EFE6]">
              {TOML_EXAMPLE}
            </pre>
          </section>

          <section id="troubleshooting" className="space-y-4 pb-12">
            <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">FAQ</p>
            <h2
              className="text-2xl font-bold text-[#23201C]"
              style={{ fontFamily: 'var(--font-display)' }}
            >
              Troubleshooting Notes
            </h2>
            <div className="space-y-4 text-sm text-[#5C574F]">
              <div className="border border-[#D6D0C4] bg-white p-5">
                <h3 className="font-mono font-semibold text-[#23201C]">Docker tab shows &ldquo;Docker Offline&rdquo;</h3>
                <p className="mt-1.5">
                  Ensure Docker Desktop, OrbStack, Colima, or <code className="font-mono text-[#C84B31]">dockerd</code> is running and your user can access{' '}
                  <code className="font-mono text-[#C84B31]">/var/run/docker.sock</code> (macOS/Linux) or{' '}
                  <code className="font-mono text-[#C84B31]">//./pipe/docker_engine</code> (Windows). Press <code className="font-mono text-[#C84B31]">R</code> to retry.
                </p>
              </div>
              <div className="border border-[#D6D0C4] bg-white p-5">
                <h3 className="font-mono font-semibold text-[#23201C]">External process logs not streaming</h3>
                <p className="mt-1.5">
                  Operating system kernels do not expose stdout/stderr pipes of already-running external processes. Press{' '}
                  <code className="font-mono text-[#C84B31]">r</code> on any process in Tab 1 to restart it under DevTop&apos;s supervisor and stream live output immediately.
                </p>
              </div>
            </div>
          </section>
        </main>
      </div>
    </div>
  );
}
