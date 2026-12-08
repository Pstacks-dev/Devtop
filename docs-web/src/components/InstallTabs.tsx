'use client';

import { useState } from 'react';

const RELEASE = 'https://github.com/Pstacks-dev/Devtop/releases/latest/download';

const INSTALLERS = [
  {
    id: 'windows',
    label: 'Windows',
    files: [{ label: 'Download Windows installer', file: 'DevTop-Setup.exe', detail: 'Windows 10 / 11 · x64 · .exe' }],
    note: 'Run the installer. It adds DevTop to your user PATH and creates a Start Menu shortcut. No Git, Rust, Node.js, or package manager required.',
  },
  {
    id: 'macos',
    label: 'macOS',
    files: [
      { label: 'Apple Silicon', file: 'DevTop-macos-arm64.dmg', detail: 'M1 / M2 / M3 / M4 · .dmg' },
      { label: 'Intel Mac', file: 'DevTop-macos-x64.dmg', detail: 'Intel · .dmg' },
    ],
    note: 'Open the disk image. The included INSTALL.txt gives the one-time terminal command to place the binary in your user-local bin folder.',
  },
  {
    id: 'linux',
    label: 'Linux',
    files: [{ label: 'Download Linux AppImage', file: 'DevTop-linux-x64.AppImage', detail: 'Linux · x86_64 · AppImage' }],
    note: 'Download, mark the file executable, and run it. No package manager or system-wide installation required.',
  },
] as const;

export function InstallTabs() {
  const [active, setActive] = useState<(typeof INSTALLERS)[number]['id']>('windows');
  const current = INSTALLERS.find((item) => item.id === active) ?? INSTALLERS[0];

  return (
    <section className="w-full border border-[#B7C3B5] bg-[#FFFEFA]">
      <div className="flex flex-wrap border-b border-[#B7C3B5] bg-[#234636]">
        {INSTALLERS.map((item) => (
          <button
            key={item.id}
            type="button"
            onClick={() => setActive(item.id)}
            className={`border-r border-[#496957] px-4 py-3 text-xs font-semibold transition ${active === item.id ? 'bg-[#F6F4EF] text-[#234636]' : 'text-[#F6F4EF] hover:bg-[#315642]'}`}
          >
            {item.label}
          </button>
        ))}
      </div>
      <div className="space-y-3 p-4">
        {current.files.map((file) => (
          <a
            key={file.file}
            href={`${RELEASE}/${file.file}`}
            className="flex flex-wrap items-center justify-between gap-3 border border-[#B7C3B5] bg-[#F6F4EF] px-4 py-3 text-[#234636] transition hover:border-[#C2764A] hover:bg-[#F4E8DE]"
          >
            <span>
              <span className="block text-sm font-semibold">{file.label}</span>
              <span className="mt-1 block font-mono text-[11px] text-[#5C574F]">{file.detail}</span>
            </span>
            <span className="font-mono text-xs font-bold">DOWNLOAD ↓</span>
          </a>
        ))}
      </div>
      <p className="border-t border-[#DDE3D9] bg-[#EEF1EA] px-4 py-3 text-xs leading-relaxed text-[#465449]">
        <span className="font-semibold text-[#234636]">INSTALL: </span>{current.note}
      </p>
    </section>
  );
}
