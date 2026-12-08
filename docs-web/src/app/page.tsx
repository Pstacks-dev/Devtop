import Link from 'next/link';
import {
  Activity,
  ArrowRight,
  Box,
  Cpu,
  FileWarning,
  GitBranch,
  HardDrive,
  Layers,
  Monitor,
  Network,
  Radio,
  RotateCcw,
  Terminal,
} from 'lucide-react';
import { Navbar } from '@/components/Navbar';
import { InstallTabs } from '@/components/InstallTabs';
import { TerminalPreview } from '@/components/TerminalPreview';

const PLATFORMS = [
  {
    os: 'macOS',
    arch: 'arm64 (Apple Silicon) • x86_64',
    socket: 'lsof -nP -iTCP -sTCP:LISTEN',
    docker: '/var/run/docker.sock • OrbStack • Colima',
    notes:
      'Zero-config Homebrew tap. Automatically detects OrbStack (~/.orbstack/run/docker.sock) and Colima sockets alongside Docker Desktop.',
  },
  {
    os: 'Linux',
    arch: 'x86_64 • aarch64 (Static musl)',
    socket: 'lsof / ss -tulnp fallback',
    docker: '/var/run/docker.sock • Rootless $DOCKER_HOST',
    notes:
      'Ships as a single static musl binary. Supports Ubuntu/Debian, Arch AUR, Fedora, and NixOS. Respects rootless Docker & Podman sockets.',
  },
  {
    os: 'Windows',
    arch: 'x86_64 • Windows 10 / 11',
    socket: 'netstat -ano (TCP & UDP)',
    docker: '//./pipe/docker_engine (Named Pipe)',
    notes:
      'Runs natively in Windows Terminal, PowerShell, or CMD. Captures full Win32 process environments for clean in-place restarts.',
  },
];

const REPLACED_TOOLS = [
  {
    tool: 'lsof -i -P',
    pain: 'Cryptic PIDs with zero context on which repo owns the port.',
    devtop: 'Maps :8080 directly to kestrel-api (Rust) via cwd traversal.',
  },
  {
    tool: 'htop / ps',
    pain: 'Killing and manually re-typing long dev commands with env vars.',
    devtop: 'Captures cmd, args, env, and cwd — use `devtop restart 3000` to restart a process.',
  },
  {
    tool: 'lazydocker',
    pain: 'Separate TUI window just to bounce Postgres or Redis.',
    devtop: 'The Docker view controls containers, compose groups, and streams logs.',
  },
  {
    tool: 'ngrok / Charles',
    pain: 'Heavy GUI or external tunnels just to inspect local JSON payloads.',
    devtop: 'Built-in hyper reverse proxy + 1-key request replay (p).',
  },
  {
    tool: 'ncdu',
    pain: 'Manually hunting gigabytes of stale node_modules and target/.',
    devtop: 'Ranks build bloat & dangling Docker images; use the cleanup command when available.',
  },
];

const FEATURES = [
  {
    num: '01',
    icon: Cpu,
    title: 'Smart Port & Project Mapper',
    keybind: 'list',
    crate: 'sysinfo + lsof/ss/netstat',
    desc: 'Scans active TCP/UDP sockets, resolves PID/CPU/RAM, and walks up cwd for package.json, Cargo.toml, go.mod, or pyproject.toml.',
  },
  {
    num: '02',
    icon: RotateCcw,
    title: 'One-Key Kill & Clean Restart',
    keybind: 'kill / restart',
    crate: 'tokio::process',
    desc: 'Terminates hung servers (SIGTERM/SIGKILL) or respawns them in-place with their exact cmd, args, env, and working directory.',
  },
  {
    num: '03',
    icon: Box,
    title: 'Live Docker & Service Control',
    keybind: 'docker',
    crate: 'bollard',
    desc: 'Talks directly to the Docker Engine socket to start, stop, restart, and inspect containers and compose stacks.',
  },
  {
    num: '04',
    icon: Terminal,
    title: 'Split-Pane Live Log Tailer',
    keybind: 'logs',
    crate: 'ratatui + tokio::sync',
    desc: 'Streams container or managed process stdout/stderr into a bottom split pane with ERROR, WARN, PANIC, and stack-trace highlighting.',
  },
  {
    num: '05',
    icon: Radio,
    title: 'Local HTTP Proxy & Sniffer',
    keybind: 'proxy',
    crate: 'hyper + tower',
    desc: 'Spins up dynamic localhost:9000 → :3000 reverse proxies to inspect methods, status codes, latency, headers, and replay requests.',
  },
  {
    num: '06',
    icon: FileWarning,
    title: '.env & Secrets Conflict Auditor',
    keybind: 'workspace',
    crate: 'walkdir',
    desc: 'Diffs .env against .env.example across workspace folders to flag missing keys, duplicate PORT= collisions, and leaked secrets.',
  },
  {
    num: '07',
    icon: GitBranch,
    title: 'Git Workspace & Dirty-Repo Radar',
    keybind: '4',
    crate: 'git2 (libgit2)',
    desc: 'Surfaces branch status, uncommitted files, unpushed commits, and stashes across every repo with quick git pull.',
  },
  {
    num: '08',
    icon: HardDrive,
    title: 'Build Artifact & Cache Bloat Cleaner',
    keybind: '4 / d',
    crate: 'walkdir + bollard',
    desc: 'Finds massive node_modules, target/, .next/, .venv/, and dangling Docker images sorted by bytes so you can reclaim GBs safely.',
  },
  {
    num: '09',
    icon: Network,
    title: 'Local Network & DNS Diagnostics',
    keybind: 'network',
    crate: 'tokio::net',
    desc: 'Runs async latency checks for local DNS resolution, gateway ping, public IP, and upstream APIs (GitHub, npm, Docker Hub).',
  },
  {
    num: '10',
    icon: Layers,
    title: '.devtop.toml Stack Launcher',
    keybind: '5 / Enter',
    crate: 'toml + serde',
    desc: 'Parses .devtop.toml profiles to boot or tear down entire multi-service dev stacks (containers + local servers + proxies) at once.',
  },
];

export default function HomePage() {
  return (
    <div className="min-h-screen bg-[#F6F4EF] text-[#23201C]">
      <Navbar />

      {/* Editorial Split Hero (60% Alabaster, 30% Sandstone/White, 10% Terracotta) */}
      <section className="bg-instrument-grid border-b border-[#D6D0C4]">
        <div className="mx-auto max-w-6xl px-4 py-16 sm:px-6 lg:py-20">
          <div className="grid gap-10 lg:grid-cols-[1.2fr_0.8fr] lg:items-end">
            <div>
              <div className="mb-5 inline-flex items-center gap-2 border border-[#C84B31]/40 bg-[#C84B31]/10 px-3 py-1 font-mono text-[11px] font-medium uppercase tracking-wider text-[#C84B31]">
                <Activity className="h-3.5 w-3.5" />
                macOS • Linux • Windows • Single Rust Binary
              </div>
              <h1
                className="text-4xl font-bold tracking-tight text-[#23201C] sm:text-5xl lg:text-[3.4rem] lg:leading-[1.06]"
                style={{ fontFamily: 'var(--font-display)' }}
              >
                Your Local Infrastructure Command Center,{' '}
                <span className="text-[#C84B31]">Inside Your Terminal.</span>
              </h1>
              <p className="mt-5 max-w-xl text-base leading-relaxed text-[#5C574F]">
                DevTop unifies port-to-project mapping, in-place process restarts, Docker control,
                live log tailing, HTTP traffic sniffing, and workspace hygiene into one fast,
                simple command-driven Rust terminal tool.
              </p>

              <div className="mt-8">
                <InstallTabs />
              </div>

              <div className="mt-5 flex flex-wrap items-center gap-5 font-mono text-xs">
                <Link
                  href="/docs"
                  className="inline-flex items-center gap-1.5 font-semibold text-[#C84B31] transition hover:underline"
                >
                  READ DOCUMENTATION <ArrowRight className="h-3.5 w-3.5" />
                </Link>
                <span className="text-[#D6D0C4]">|</span>
                <Link href="/docs#macos-linux" className="text-[#5C574F] transition hover:text-[#23201C]">
                  macOS &amp; Linux Setup Notes
                </Link>
                <span className="text-[#D6D0C4]">|</span>
                <Link href="/docs#toml" className="text-[#5C574F] transition hover:text-[#23201C]">
                  .devtop.toml Reference
                </Link>
              </div>
            </div>

            {/* Hardware Spec Telemetry Card */}
            <div className="border border-[#D6D0C4] bg-white p-5 font-mono text-xs shadow-sm">
              <div className="mb-4 flex items-center justify-between border-b border-[#E5E0D5] pb-2.5">
                <span className="font-semibold text-[#C84B31]">SYSTEM SPECIFICATION</span>
                <span className="text-[#5C574F]">ZERO RUNTIME DEPS</span>
              </div>
              <dl className="space-y-3">
                <div className="flex justify-between gap-4 border-b border-[#F0ECE3] pb-2">
                  <dt className="text-[#787166]">ENGINE</dt>
                  <dd className="text-right font-medium text-[#23201C]">Rust + Tokio Async + Ratatui</dd>
                </div>
                <div className="flex justify-between gap-4 border-b border-[#F0ECE3] pb-2">
                  <dt className="text-[#787166]">BINARY FOOTPRINT</dt>
                  <dd className="text-right font-medium text-[#23201C]">~6.4 MB Static Binary</dd>
                </div>
                <div className="flex justify-between gap-4 border-b border-[#F0ECE3] pb-2">
                  <dt className="text-[#787166]">UI LATENCY</dt>
                  <dd className="text-right font-medium text-[#23201C]">60 FPS Non-Blocking Poll</dd>
                </div>
                <div className="flex justify-between gap-4 border-b border-[#F0ECE3] pb-2">
                  <dt className="text-[#787166]">DOCKER API</dt>
                  <dd className="text-right font-medium text-[#23201C]">Bollard (Unix Socket &amp; Named Pipe)</dd>
                </div>
                <div className="flex justify-between gap-4">
                  <dt className="text-[#787166]">NAVIGATION</dt>
                  <dd className="text-right font-semibold text-[#C84B31]">Keyboard + plain-language commands</dd>
                </div>
              </dl>
            </div>
          </div>

          <div className="mt-12">
            <TerminalPreview />
          </div>
        </div>
      </section>

      {/* Cross-Platform Support & Notes */}
      <section id="platforms" className="border-b border-[#D6D0C4] bg-[#ECE8DF] py-20">
        <div className="mx-auto max-w-6xl px-4 sm:px-6">
          <div className="mb-10 flex flex-col justify-between gap-4 md:flex-row md:items-end">
            <div>
              <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">
                CROSS-PLATFORM ARCHITECTURE
              </p>
              <h2
                className="mt-1 text-2xl font-bold tracking-tight text-[#23201C] sm:text-3xl"
                style={{ fontFamily: 'var(--font-display)' }}
              >
                Native on macOS, Linux, and Windows
              </h2>
            </div>
            <Link
              href="/docs#macos-linux"
              className="inline-flex items-center gap-1.5 font-mono text-xs font-semibold text-[#C84B31] hover:underline"
            >
              Platform Setup &amp; Permissions Guide <ArrowRight className="h-3.5 w-3.5" />
            </Link>
          </div>

          <div className="grid gap-px border border-[#D6D0C4] bg-[#D6D0C4] md:grid-cols-3">
            {PLATFORMS.map((p) => (
              <div key={p.os} className="bg-white p-6">
                <div className="mb-4 flex items-center justify-between">
                  <span className="flex items-center gap-2 font-mono text-base font-semibold text-[#23201C]">
                    <Monitor className="h-4 w-4 text-[#C84B31]" />
                    {p.os}
                  </span>
                  <span className="border border-[#D6D0C4] bg-[#F6F4EF] px-2 py-0.5 font-mono text-[10px] text-[#5C574F]">
                    {p.arch}
                  </span>
                </div>
                <div className="mb-4 space-y-2 border-y border-[#E5E0D5] py-3 font-mono text-[11px]">
                  <div>
                    <span className="text-[#787166]">SOCKETS: </span>
                    <span className="font-medium text-[#23201C]">{p.socket}</span>
                  </div>
                  <div>
                    <span className="text-[#787166]">DOCKER: </span>
                    <span className="text-[#5C574F]">{p.docker}</span>
                  </div>
                </div>
                <p className="text-sm leading-relaxed text-[#5C574F]">{p.notes}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Why DevTop Matrix */}
      <section id="why" className="border-b border-[#D6D0C4] bg-[#F6F4EF] py-20">
        <div className="mx-auto max-w-6xl px-4 sm:px-6">
          <div className="mb-10 max-w-2xl">
            <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">
              CONSOLIDATION
            </p>
            <h2
              className="mt-1 text-2xl font-bold tracking-tight text-[#23201C] sm:text-3xl"
              style={{ fontFamily: 'var(--font-display)' }}
            >
              Replace 5 fragmented CLI tools with one TUI
            </h2>
            <p className="mt-2 text-sm text-[#5C574F]">
              Stop alt-tabbing between terminal splits to find out what is holding port 3000, why a
              container stalled, or where 20 GB of SSD space disappeared.
            </p>
          </div>

          <div className="overflow-hidden border border-[#D6D0C4] bg-white shadow-sm">
            <div className="grid grid-cols-1 border-b border-[#D6D0C4] bg-[#ECE8DF] font-mono text-[11px] uppercase tracking-wider md:grid-cols-3">
              <div className="px-5 py-3 text-[#5C574F]">Legacy Tool</div>
              <div className="px-5 py-3 text-[#5C574F]">The Friction</div>
              <div className="px-5 py-3 font-semibold text-[#C84B31]">DevTop Replacement</div>
            </div>
            {REPLACED_TOOLS.map((row) => (
              <div
                key={row.tool}
                className="grid grid-cols-1 divide-y divide-[#E5E0D5] border-b border-[#E5E0D5] last:border-b-0 md:grid-cols-3 md:divide-x md:divide-y-0"
              >
                <div className="px-5 py-4 font-mono text-sm font-semibold text-[#23201C]">
                  {row.tool}
                </div>
                <div className="px-5 py-4 text-sm text-[#5C574F]">{row.pain}</div>
                <div className="px-5 py-4 text-sm font-medium text-[#23201C]">{row.devtop}</div>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* 10 Modules Spec Grid */}
      <section id="features" className="bg-[#F6F4EF] py-20">
        <div className="mx-auto max-w-6xl px-4 sm:px-6">
          <div className="mb-12 max-w-2xl">
            <p className="font-mono text-xs font-semibold uppercase tracking-wider text-[#C84B31]">
              MODULE SPECIFICATION
            </p>
            <h2
              className="mt-1 text-2xl font-bold tracking-tight text-[#23201C] sm:text-3xl"
              style={{ fontFamily: 'var(--font-display)' }}
            >
              10 Built-in Modules. Zero Context Switching.
            </h2>
            <p className="mt-2 text-sm text-[#5C574F]">
              Switch views instantly with <code className="font-mono font-semibold text-[#C84B31]">1–5</code> or{' '}
              <code className="font-mono font-semibold text-[#C84B31]">Tab</code>, move with{' '}
              <code className="font-mono font-semibold text-[#C84B31]">j/k</code>, and filter with{' '}
              <code className="font-mono font-semibold text-[#C84B31]">/</code>.
            </p>
          </div>

          <div className="grid gap-px border border-[#D6D0C4] bg-[#D6D0C4] sm:grid-cols-2 lg:grid-cols-3">
            {FEATURES.map((f) => {
              const Icon = f.icon;
              return (
                <div
                  key={f.num}
                  className="group flex flex-col justify-between bg-white p-6 transition hover:bg-[#FAF8F4]"
                >
                  <div>
                    <div className="mb-4 flex items-center justify-between font-mono text-xs">
                      <span className="flex items-center gap-2 font-semibold text-[#C84B31]">
                        <Icon className="h-4 w-4" />
                        <span>{f.num}</span>
                      </span>
                      <span className="border border-[#D6D0C4] bg-[#ECE8DF] px-2 py-0.5 text-[11px] text-[#23201C]">
                        [{f.keybind}]
                      </span>
                    </div>
                    <h3 className="text-base font-semibold text-[#23201C]">{f.title}</h3>
                    <p className="mt-2 text-sm leading-relaxed text-[#5C574F]">{f.desc}</p>
                  </div>
                  <div className="mt-5 border-t border-[#E5E0D5] pt-3 font-mono text-[11px] text-[#787166]">
                    CRATE: <span className="font-medium text-[#23201C]">{f.crate}</span>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      <footer className="border-t border-[#D6D0C4] bg-[#ECE8DF] py-10">
        <div className="mx-auto flex max-w-6xl flex-col items-center justify-between gap-4 px-4 font-mono text-xs text-[#5C574F] sm:flex-row sm:px-6">
          <span>DEVTOP // Built in Rust with ratatui, tokio, sysinfo &amp; bollard.</span>
          <span>MIT License • macOS / Linux / Windows</span>
        </div>
      </footer>
    </div>
  );
}
