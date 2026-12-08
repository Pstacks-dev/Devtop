'use client';

import { useState } from 'react';
import { Check, Copy } from 'lucide-react';

const INSTALL_METHODS = [
  {
    id: 'windows',
    label: 'Windows (WinGet)',
    cmd: 'winget install --id Pstacks.DevTop -e',
    note: 'The command is prepared, but it will work only after the first DevTop package is accepted and indexed by the WinGet Community Repository. Until then, use the source-build instructions in the repository.',
  },
  {
    id: 'macos',
    label: 'macOS',
    cmd: 'git clone https://github.com/Pstacks-dev/Devtop.git && cd Devtop/cli && cargo install --path .',
    note: 'Builds the current source locally. Install Git and Rust first. Homebrew distribution is not published yet.',
  },
  {
    id: 'linux',
    label: 'Linux',
    cmd: 'git clone https://github.com/Pstacks-dev/Devtop.git && cd Devtop/cli && cargo install --path .',
    note: 'Builds the current source locally. Install Git and Rust first. A packaged installer is not published yet.',
  },
] as const;

export function InstallTabs() {
  const [active, setActive] = useState<(typeof INSTALL_METHODS)[number]['id']>('windows');
  const [copied, setCopied] = useState(false);
  const current = INSTALL_METHODS.find((m) => m.id === active) ?? INSTALL_METHODS[0];

  const handleCopy = async () => {
    await navigator.clipboard.writeText(current.cmd);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="w-full border border-[#B7C3B5] bg-[#FFFEFA]">
      <div className="flex flex-wrap items-center border-b border-[#B7C3B5] bg-[#234636]">
        {INSTALL_METHODS.map((m) => (
          <button key={m.id} onClick={() => setActive(m.id)}
            className={`border-r border-[#496957] px-3.5 py-2 text-xs transition ${active === m.id ? 'bg-[#F6F4EF] font-semibold text-[#234636]' : 'text-[#F6F4EF] hover:bg-[#315642]'}`}>
            {m.label}
          </button>
        ))}
      </div>
      <div className="flex items-start justify-between gap-3 px-4 py-3.5 font-mono text-xs sm:text-sm">
        <code className="overflow-x-auto whitespace-pre-wrap break-all text-[#23201C]">{current.cmd}</code>
        <button onClick={handleCopy} aria-label="Copy install command"
          className="flex shrink-0 items-center gap-1.5 border border-[#B7C3B5] bg-[#F6F4EF] px-2.5 py-1 text-[11px] text-[#234636] hover:border-[#C2764A] hover:bg-[#F4E8DE]">
          {copied ? <><Check className="h-3.5 w-3.5" /> COPIED</> : <><Copy className="h-3.5 w-3.5" /> COPY</>}
        </button>
      </div>
      <div className="border-t border-[#DDE3D9] bg-[#EEF1EA] px-4 py-2 text-xs text-[#465449]">
        <span className="font-semibold text-[#234636]">NOTE: </span>{current.note}
      </div>
    </div>
  );
}
