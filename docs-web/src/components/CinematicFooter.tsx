'use client';

import Link from 'next/link';
import { ArrowUpRight, Github } from 'lucide-react';
import { DevTopMark } from '@/components/DevTopMark';

const productLinks = [
  { label: 'Features', href: '/#features' },
  { label: 'What’s new', href: '/#new-in-022' },
  { label: 'Download', href: '/#download' },
  { label: 'Documentation', href: '/docs' },
];

export function CinematicFooter() {
  return (
    <footer className="cinematic-footer static-footer">
      <div className="static-footer-main">
        <div className="static-footer-brand">
          <Link href="/" className="static-footer-logo">
            <DevTopMark className="static-footer-mark" />
            <span>DEVTOP</span>
          </Link>
          <p>A focused workspace for the tools, processes and services that keep your development environment moving.</p>
          <span className="static-footer-status"><i /> LOCAL FIRST. BUILT FOR DEVELOPERS.</span>
        </div>

        <div className="static-footer-column">
          <h3>PRODUCT</h3>
          {productLinks.map((item) => (
            <Link href={item.href} key={item.label}>{item.label}<ArrowUpRight size={13} /></Link>
          ))}
        </div>

        <div className="static-footer-column">
          <h3>PROJECT</h3>
          <a href="https://github.com/Pstacks-dev/Devtop" target="_blank" rel="noreferrer">GitHub <ArrowUpRight size={13} /></a>
          <a href="https://github.com/Pstacks-dev/Devtop/releases" target="_blank" rel="noreferrer">Releases <ArrowUpRight size={13} /></a>
          <a href="https://github.com/Pstacks-dev/Devtop/issues" target="_blank" rel="noreferrer">Report an issue <ArrowUpRight size={13} /></a>
        </div>

        <Link href="/#download" className="static-footer-cta">
          <span>READY WHEN YOU ARE</span>
          <strong>Take control<br />of your local stack.</strong>
          <b>Get DevTop <ArrowUpRight size={16} /></b>
        </Link>
      </div>

      <div className="static-footer-bottom">
        <span>© {new Date().getFullYear()} DEVTOP. OPEN SOURCE SOFTWARE.</span>
        <span>WINDOWS · macOS · LINUX</span>
        <a href="https://github.com/Pstacks-dev/Devtop" target="_blank" rel="noreferrer"><Github size={14} /> SOURCE CODE</a>
      </div>
    </footer>
  );
}
