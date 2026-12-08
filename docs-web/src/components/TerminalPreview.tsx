'use client';

import { useState } from 'react';

type PreviewTab = 'ports' | 'docker' | 'proxy' | 'workspace' | 'network';

const PORTS_ROWS = [
  { port: ':3000', proto: 'TCP', project: 'kestrel-web (:3000)', stack: 'node', pid: '48210', cpu: '2.4%', ram: '184M', cwd: '~/code/kestrel/web' },
  { port: ':8080', proto: 'TCP', project: 'kestrel-api (:8080)', stack: 'rust', pid: '48902', cpu: '0.8%', ram: '24M', cwd: '~/code/kestrel/api' },
  { port: ':5432', proto: 'TCP', project: 'postgres-16 (:5432)', stack: 'sys', pid: '11204', cpu: '0.3%', ram: '92M', cwd: '/var/lib/postgresql' },
  { port: ':6379', proto: 'TCP', project: 'redis-server (:6379)', stack: 'sys', pid: '11288', cpu: '0.1%', ram: '18M', cwd: '/var/lib/redis' },
  { port: ':9000', proto: 'TCP', project: 'devtop-proxy (:9000)', stack: 'rust', pid: '49011', cpu: '0.2%', ram: '9M', cwd: '~/code/kestrel' },
];

const DOCKER_ROWS = [
  { name: 'kestrel-postgres', image: 'postgres:16-alpine', state: 'running', status: 'Up 4 hours', ports: '5432:5432', compose: 'kestrel' },
  { name: 'kestrel-redis', image: 'redis:7-alpine', state: 'running', status: 'Up 4 hours', ports: '6379:6379', compose: 'kestrel' },
  { name: 'mailpit-local', image: 'axllent/mailpit:latest', state: 'running', status: 'Up 2 days', ports: '8025:8025', compose: '-' },
  { name: 'minio-s3', image: 'minio/minio:latest', state: 'exited', status: 'Exited (0) 3h ago', ports: '-', compose: 'kestrel' },
];

const PROXY_ROWS = [
  { method: 'POST', path: '/api/v1/auth/session', status: '200', ms: '14ms', size: '1.2KB' },
  { method: 'GET', path: '/api/v1/workspaces/active', status: '200', ms: '6ms', size: '4.8KB' },
  { method: 'PUT', path: '/api/v1/webhooks/stripe', status: '500', ms: '82ms', size: '412B' },
  { method: 'GET', path: '/api/v1/healthz', status: '200', ms: '2ms', size: '64B' },
];

const WORKSPACE_ROWS = [
  { repo: 'kestrel-api', branch: 'feat/jwt-refresh', dirty: '3 files', unpushed: '↑2', bloat: 'target/ (4.2 GB)', env: 'OK' },
  { repo: 'kestrel-web', branch: 'main', dirty: 'clean', unpushed: '0', bloat: 'node_modules/ (1.4 GB)', env: 'MISSING: STRIPE_KEY' },
  { repo: 'infra-scripts', branch: 'fix/helm-values', dirty: '1 file', unpushed: '↑1', bloat: '.venv/ (620 MB)', env: 'PORT=3000 COLLISION' },
];

const NETWORK_ROWS = [
  { target: 'Local DNS (192.168.1.1)', latency: '1.8 ms', status: 'REACHABLE' },
  { target: 'Default Gateway', latency: '0.9 ms', status: 'REACHABLE' },
  { target: 'api.github.com:443', latency: '18.4 ms', status: '200 OK' },
  { target: 'registry.npmjs.org:443', latency: '22.1 ms', status: '200 OK' },
  { target: 'registry-1.docker.io:443', latency: '31.7 ms', status: '200 OK' },
];

export function TerminalPreview() {
  const [tab, setTab] = useState<PreviewTab>('ports');
  const [showLogs, setShowLogs] = useState(true);

  return (
    <div className="border border-[#C9C1B2] bg-[#234636] shadow-lg">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#496957] bg-[#315642] px-4 py-2">
        <div className="flex items-center gap-3 font-mono text-[11px] text-[#C5BCB0]">
          <span className="inline-block h-2 w-2 rounded-full bg-[#E07A5F]" />
          <span>DEVTOP // example interface — sample data</span>
        </div>
        <button
          onClick={() => setShowLogs((s) => !s)}
          className="border border-[#617968] bg-[#2B2622] px-2.5 py-0.5 font-mono text-[11px] text-[#F2CC8F] transition hover:border-[#E07A5F]"
        >
          [logs] {showLogs ? 'HIDE LOG DRAWER' : 'SHOW LOG DRAWER'}
        </button>
      </div>

      <div className="p-3 font-mono text-xs leading-relaxed">
        <div className="mb-2 flex flex-wrap items-center justify-between gap-2 border border-[#3E3731] bg-[#1F4030] px-2.5 py-1.5">
          <div className="flex flex-wrap items-center gap-3">
            <span className="bg-[#C84B31] px-1.5 py-0.5 font-bold text-white">DEVTOP</span>
            {(
              [
                ['ports', '1 Ports'],
                ['docker', '2 Docker'],
                ['proxy', '3 Proxy'],
                ['workspace', '4 Workspace'],
                ['network', '5 Network'],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                onClick={() => setTab(id)}
                className={
                  tab === id
                    ? 'font-semibold text-[#F2CC8F] underline decoration-[#E07A5F] underline-offset-4'
                    : 'text-[#9E9589] hover:text-[#F5EFE6]'
                }
              >
                {label}
              </button>
            ))}
          </div>
          <div className="text-[11px] text-[#A3B18A]">CPU 11.4% | RAM 14.2/32.0G</div>
        </div>

        <div className="overflow-x-auto border border-[#3E3731] p-2.5">
          {tab === 'ports' && (
            <table className="w-full text-left">
              <thead>
                <tr className="text-[#F2CC8F]">
                  <th className="pb-1.5 pr-3">PORT</th>
                  <th className="pb-1.5 pr-3">PROJECT / PROCESS</th>
                  <th className="pb-1.5 pr-3">STACK</th>
                  <th className="pb-1.5 pr-3">PID</th>
                  <th className="pb-1.5 pr-3">CPU%</th>
                  <th className="pb-1.5 pr-3">RAM</th>
                  <th className="hidden pb-1.5 md:table-cell">CWD</th>
                </tr>
              </thead>
              <tbody>
                {PORTS_ROWS.map((r, i) => (
                  <tr key={r.pid} className={i === 1 ? 'bg-[#3D3630] text-white' : 'text-[#DED6CA]'}>
                    <td className="py-0.5 pr-3 text-[#F2CC8F]">{i === 1 ? '▶ ' : '  '}{r.port}</td>
                    <td className="py-0.5 pr-3 font-medium">{r.project}</td>
                    <td
                      className={`py-0.5 pr-3 ${
                        r.stack === 'node'
                          ? 'text-[#A3B18A]'
                          : r.stack === 'rust'
                          ? 'text-[#E07A5F]'
                          : 'text-[#9E9589]'
                      }`}
                    >
                      {r.stack}
                    </td>
                    <td className="py-0.5 pr-3">{r.pid}</td>
                    <td className="py-0.5 pr-3">{r.cpu}</td>
                    <td className="py-0.5 pr-3">{r.ram}</td>
                    <td className="hidden py-0.5 text-[#9E9589] md:table-cell">{r.cwd}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}

          {tab === 'docker' && (
            <table className="w-full text-left">
              <thead>
                <tr className="text-[#F2CC8F]">
                  <th className="pb-1.5 pr-3">CONTAINER</th>
                  <th className="pb-1.5 pr-3">IMAGE</th>
                  <th className="pb-1.5 pr-3">STATE</th>
                  <th className="pb-1.5 pr-3">STATUS</th>
                  <th className="pb-1.5 pr-3">PORTS</th>
                  <th className="hidden pb-1.5 sm:table-cell">COMPOSE</th>
                </tr>
              </thead>
              <tbody>
                {DOCKER_ROWS.map((c, i) => (
                  <tr key={c.name} className={i === 0 ? 'bg-[#3D3630] text-white' : 'text-[#DED6CA]'}>
                    <td className="py-0.5 pr-3 font-medium">{i === 0 ? '▶ ' : '  '}{c.name}</td>
                    <td className="py-0.5 pr-3 text-[#9E9589]">{c.image}</td>
                    <td className={`py-0.5 pr-3 ${c.state === 'running' ? 'text-[#A3B18A]' : 'text-[#E07A5F]'}`}>
                      {c.state}
                    </td>
                    <td className="py-0.5 pr-3">{c.status}</td>
                    <td className="py-0.5 pr-3 text-[#F2CC8F]">{c.ports}</td>
                    <td className="hidden py-0.5 text-[#9E9589] sm:table-cell">{c.compose}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}

          {tab === 'proxy' && (
            <table className="w-full text-left">
              <thead>
                <tr className="text-[#F2CC8F]">
                  <th className="pb-1.5 pr-3">METHOD</th>
                  <th className="pb-1.5 pr-3">PATH (localhost:9000 → :3000)</th>
                  <th className="pb-1.5 pr-3">STATUS</th>
                  <th className="pb-1.5 pr-3">LATENCY</th>
                  <th className="pb-1.5">SIZE</th>
                </tr>
              </thead>
              <tbody>
                {PROXY_ROWS.map((req, i) => (
                  <tr key={req.path} className={i === 2 ? 'bg-[#3D3630] text-white' : 'text-[#DED6CA]'}>
                    <td className="py-0.5 pr-3 text-[#F2CC8F]">{i === 2 ? '▶ ' : '  '}{req.method}</td>
                    <td className="py-0.5 pr-3">{req.path}</td>
                    <td className={`py-0.5 pr-3 ${req.status === '500' ? 'font-bold text-[#E07A5F]' : 'text-[#A3B18A]'}`}>
                      {req.status}
                    </td>
                    <td className="py-0.5 pr-3">{req.ms}</td>
                    <td className="py-0.5 text-[#9E9589]">{req.size}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}

          {tab === 'workspace' && (
            <table className="w-full text-left">
              <thead>
                <tr className="text-[#F2CC8F]">
                  <th className="pb-1.5 pr-3">REPO</th>
                  <th className="pb-1.5 pr-3">BRANCH</th>
                  <th className="pb-1.5 pr-3">STATUS</th>
                  <th className="pb-1.5 pr-3">BLOAT</th>
                  <th className="pb-1.5">.ENV AUDIT</th>
                </tr>
              </thead>
              <tbody>
                {WORKSPACE_ROWS.map((w, i) => (
                  <tr key={w.repo} className={i === 1 ? 'bg-[#3D3630] text-white' : 'text-[#DED6CA]'}>
                    <td className="py-0.5 pr-3 font-medium">{i === 1 ? '▶ ' : '  '}{w.repo}</td>
                    <td className="py-0.5 pr-3 text-[#9E9589]">{w.branch} {w.unpushed !== '0' ? w.unpushed : ''}</td>
                    <td className={`py-0.5 pr-3 ${w.dirty === 'clean' ? 'text-[#A3B18A]' : 'text-[#F2CC8F]'}`}>
                      {w.dirty}
                    </td>
                    <td className="py-0.5 pr-3 text-[#DED6CA]">{w.bloat}</td>
                    <td className={`py-0.5 ${w.env === 'OK' ? 'text-[#A3B18A]' : 'text-[#E07A5F]'}`}>{w.env}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}

          {tab === 'network' && (
            <table className="w-full text-left">
              <thead>
                <tr className="text-[#F2CC8F]">
                  <th className="pb-1.5 pr-3">DIAGNOSTIC TARGET</th>
                  <th className="pb-1.5 pr-3">LATENCY</th>
                  <th className="pb-1.5">STATUS</th>
                </tr>
              </thead>
              <tbody>
                {NETWORK_ROWS.map((n, i) => (
                  <tr key={n.target} className={i === 0 ? 'bg-[#3D3630] text-white' : 'text-[#DED6CA]'}>
                    <td className="py-0.5 pr-3">{i === 0 ? '▶ ' : '  '}{n.target}</td>
                    <td className="py-0.5 pr-3 text-[#F2CC8F]">{n.latency}</td>
                    <td className="py-0.5 text-[#A3B18A]">{n.status}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>

        {showLogs && (
          <div className="mt-2 border border-[#E07A5F]/60 bg-[#231F1B] p-2.5">
            <div className="mb-1 text-[11px] font-semibold text-[#F2CC8F]">
              EXAMPLE LOG OUTPUT — kestrel-api (:8080)
            </div>
            <div className="space-y-0.5 text-[11px]">
              <div>
                <span className="text-[#877F74]">14:28:01 </span>
                <span className="text-[#DED6CA]">INFO kestrel_api::server listening on 0.0.0.0:8080</span>
              </div>
              <div>
                <span className="text-[#877F74]">14:28:04 </span>
                <span className="text-[#F2CC8F]">WARN connection pool latency 48ms (threshold 30ms)</span>
              </div>
              <div>
                <span className="text-[#877F74]">14:28:09 </span>
                <span className="font-bold text-[#E07A5F]">ERROR stripe webhook signature verification failed: invalid header</span>
              </div>
              <div>
                <span className="text-[#877F74]">14:28:09 </span>
                <span className="text-[#E8A598]">  at kestrel_api::routes::webhooks::verify (src/routes/webhooks.rs:84)</span>
              </div>
            </div>
          </div>
        )}

        <div className="mt-2 flex flex-wrap justify-between gap-2 text-[11px] text-[#9E9589]">
          <span className="text-[#A3B18A]">Try: devtop list  ·  devtop search node  ·  devtop restart 3000</span>
          <span>devtop kill 3000  ·  devtop logs 3000  ·  devtop help</span>
        </div>
      </div>
    </div>
  );
}
