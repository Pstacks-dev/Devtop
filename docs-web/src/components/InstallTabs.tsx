'use client';
import { useState } from 'react';
import { Monitor, Apple, Terminal, Download, ExternalLink } from 'lucide-react';

const OPTIONS = [
  { id: 'windows', name: 'Windows', meta: 'WINDOWS 10 / 11 · x64', size: 'SETUP EXECUTABLE', file: 'DevTop-Setup.exe', description: 'A guided installer places DevTop in your user programs folder, adds it to PATH, and creates Start Menu shortcuts.', steps: ['Run DevTop-Setup.exe', 'Keep or change the install folder', 'Finish, then open a new terminal and run devtop'] },
  { id: 'macos', name: 'macOS', meta: 'INTEL + APPLE SILICON · UNIVERSAL', size: 'UNIVERSAL DISK IMAGE', file: 'DevTop-macos-universal.dmg', description: 'One universal disk image for Intel and Apple Silicon Macs. Open the included package installer and follow the macOS installation steps.', steps: ['Open DevTop-macos-universal.dmg', 'Double-click DevTop-Installer.pkg', 'Open Terminal and run devtop'] },
  { id: 'linux', name: 'Linux', meta: 'LINUX · x86_64', size: 'PORTABLE APPIMAGE', file: 'DevTop-linux-x86_64.AppImage', description: 'A portable single-file build. No package manager, repository clone, or Rust toolchain required.', steps: ['Download the AppImage', 'Run chmod +x DevTop-linux-x86_64.AppImage', 'Launch it from your terminal'] },
];

const RELEASE_DOWNLOAD = 'https://github.com/Pstacks-dev/Devtop/releases/latest/download/';
const RELEASES_PAGE = 'https://github.com/Pstacks-dev/Devtop/releases';

export function InstallTabs() {
  const [active, setActive] = useState('windows');
  const selected = OPTIONS.find((option) => option.id === active)!;
  return (
    <section className="install-picker">
      <div className="install-tabs" role="tablist" aria-label="Choose your operating system">
        {OPTIONS.map((option) => {
          const Icon = option.id === 'windows' ? Monitor : option.id === 'macos' ? Apple : Terminal;
          return <button key={option.id} role="tab" aria-selected={active === option.id} aria-controls="installer-detail" className={active === option.id ? 'active' : ''} onClick={() => setActive(option.id)}>
            <Icon size={16} />{option.name}<span>{active === option.id ? '●' : '○'}</span>
          </button>;
        })}
      </div>
      <div className="install-detail" id="installer-detail">
        <div className="install-main">
          <span className="install-meta">{selected.meta}</span>
          <h3>{selected.name} build</h3>
          <p>{selected.description}</p>
          <a className="install-download" href={RELEASE_DOWNLOAD + selected.file} aria-label={'Download ' + selected.file + ' from GitHub Releases'}>
            <Download size={17} />Download for {selected.name}
          </a>
          <small>{selected.size} · GITHUB RELEASE DOWNLOAD</small>
          <a className="install-status-link" href={RELEASES_PAGE} target="_blank" rel="noreferrer">View all releases <ExternalLink size={13} /></a>
        </div>
        <div className="install-steps">
          <span>INSTALL IN THREE STEPS</span>
          {selected.steps.map((step, index) => <div key={step}><b>0{index + 1}</b><p>{step}</p></div>)}
          <a href={RELEASES_PAGE} target="_blank" rel="noreferrer">Release notes and previous versions <ExternalLink size={13} /></a>
        </div>
      </div>
    </section>
  );
}
