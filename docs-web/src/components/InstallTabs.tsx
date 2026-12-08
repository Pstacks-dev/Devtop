'use client';

import { useState } from 'react';
import { Check, Copy } from 'lucide-react';

const INSTALL_METHODS = [
  {
    id: 'macos',
    label: 'macOS (Brew)',
    cmd: 'brew install devtop-sh/tap/devtop',
    note: 'Universal binary for Apple Silicon (arm64) & Intel (x86_64). Uses lsof + Docker/OrbStack.',
  },
  {
    id: 'linux',
    label: 'Linux (Shell)',
    cmd: 'curl -fsSL https://get.devtop.sh | sh',
    note: 'Static musl binary for x86_64 & aarch64. Also on Arch AUR (yay -S devtop-bin) & Nix.',
  },
  {
    id: 'cargo',
    label: 'Cargo (All OS)',
    cmd: 'cargo install devtop --locked',
    note: 'Builds from source with Rust 1.80+ on macOS, Linux, and Windows.',
  },
  {
    id: 'windows',
    label: 'Windows',
    cmd: 'winget install DevTop.DevTop',
    note: 'Native Win32 console & Windows Terminal support via netstat + Docker named pipe.',
  },
] as const;

export function InstallTabs() {
  const [active, setActive] = useState<(typeof INSTALL_METHODS)[number]['id']>('macos');
  const [copied, setCopied] = useState(false);

  const current = INSTALL_METHODS.find((m) => m.id === active) ?? INSTALL_METHODS[0];

  const handleCopy = async () => {
    await navigator.clipboard.writeText(current.cmd);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="w-full border border-[#D6D0C4] bg-white shadow-sm">
      <div className="flex flex-wrap items-center border-b border-[#D6D0C4] bg-[#ECE8DF]">
        {INSTALL_METHODS.map((m) => (
          <button
            key={m.id}
            onClick={() => setActive(m.id)}
            className={`border-r border-[#D6D0C4] px-3.5 py-2 font-mono text-[11px] uppercase tracking-wider transition ${
              active === m.id
                ? 'bg-white font-semibold text-[#C84B31] shadow-[inset_0_-2px_0_#C84B31]'
                : 'text-[#5C574F] hover:text-[#23201C]'
            }`}
          >
            {m.label}
          </button>
        ))}
      </div>

      <div className="flex items-center justify-between gap-3 px-4 py-3.5 font-mono text-sm">
        <div className="overflow-x-auto whitespace-nowrap text-[#23201C]">
          <span className="mr-2.5 select-none font-semibold text-[#C84B31]">$</span>
          {current.cmd}
        </div>
        <button
          onClick={handleCopy}
          aria-label="Copy install command"
          className="flex shrink-0 items-center gap-1.5 border border-[#D6D0C4] bg-[#ECE8DF] px-2.5 py-1 font-mono text-[11px] text-[#23201C] transition hover:border-[#C84B31] hover:bg-[#C84B31] hover:text-white"
        >
          {copied ? (
            <>
              <Check className="h-3.5 w-3.5" />
              COPIED
            </>
          ) : (
            <>
              <Copy className="h-3.5 w-3.5" />
              COPY
            </>
          )}
        </button>
      </div>

      <div className="border-t border-[#E5E0D5] bg-[#FAF8F4] px-4 py-2 font-mono text-[11px] text-[#5C574F]">
        <span className="font-semibold text-[#C84B31]">NOTE:</span> {current.note}
      </div>
    </div>
  );
}
