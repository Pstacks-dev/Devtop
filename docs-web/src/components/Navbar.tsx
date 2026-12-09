import Link from 'next/link';
import { ArrowUpRight } from 'lucide-react';
import { DevTopMark } from '@/components/DevTopMark';

export function Navbar() {
  return (
    <header className="site-nav">
      <div className="nav-inner">
        <Link href="/" className="brand-mark" aria-label="DevTop home">
          <DevTopMark className="brand-symbol" />
          <span className="brand-word">DEVTOP</span>
          <small>LOCAL DEV WORKBENCH</small>
        </Link>
        <nav>
          <Link href="/#features">Toolkit</Link>
          <Link href="/#new-in-022">New in 0.2.2</Link>
          <Link href="/#download">Downloads</Link>
          <Link href="/docs">Field guide <ArrowUpRight size={14}/></Link>
        </nav>
      </div>
    </header>
  );
}