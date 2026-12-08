import Link from 'next/link';
import { Terminal, ArrowUpRight } from 'lucide-react';

export function Navbar() {
  return (
    <header className="sticky top-0 z-50 border-b border-[#D6D0C4] bg-[#F6F4EF]/90 backdrop-blur-md">
      <div className="mx-auto flex h-14 max-w-6xl items-center justify-between px-4 sm:px-6">
        <Link href="/" className="flex items-center gap-3 font-mono text-xs tracking-wider">
          <span className="flex h-7 w-7 items-center justify-center border border-[#C84B31] bg-[#C84B31] text-white">
            <Terminal className="h-3.5 w-3.5" />
          </span>
          <span className="font-semibold text-[#23201C]">DEVTOP</span>
          <span className="hidden items-center gap-1.5 border border-[#D6D0C4] bg-[#ECE8DF] px-2 py-0.5 text-[10px] text-[#5C574F] sm:inline-flex">
            <span className="h-1.5 w-1.5 rounded-full bg-[#C84B31]" />
            v0.1.0 • RUST TUI
          </span>
        </Link>

        <nav className="flex items-center gap-6 font-mono text-xs text-[#5C574F]">
          <Link href="/#platforms" className="hidden transition hover:text-[#23201C] sm:inline">
            Platforms
          </Link>
          <Link href="/#why" className="hidden transition hover:text-[#23201C] md:inline">
            Comparison
          </Link>
          <Link href="/#features" className="transition hover:text-[#23201C]">
            Modules
          </Link>
          <Link
            href="/docs"
            className="inline-flex items-center gap-1 border border-[#C84B31] bg-[#C84B31] px-3 py-1.5 text-white transition hover:bg-[#A63A23]"
          >
            Docs
            <ArrowUpRight className="h-3.5 w-3.5" />
          </Link>
        </nav>
      </div>
    </header>
  );
}
