import Link from 'next/link';
import { ArrowUpRight } from 'lucide-react';
export function Navbar(){return <header className="site-nav"><div className="nav-inner"><Link href="/" className="brand-mark"><span>DT</span><b>DEVTOP</b><small>LOCAL DEV WORKBENCH</small></Link><nav><Link href="/#features">Toolkit</Link><Link href="/#download">Downloads</Link><Link href="/docs">Field guide <ArrowUpRight size={14}/></Link></nav></div></header>}
