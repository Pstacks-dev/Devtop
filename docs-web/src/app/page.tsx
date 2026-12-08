import Link from 'next/link';
import { Activity, ArrowRight, ArrowUpRight, Box, Cpu, FileWarning, GitBranch, HardDrive, Layers, Network, Radio, RotateCcw, Zap } from 'lucide-react';
import { Navbar } from '@/components/Navbar';
import { InstallTabs } from '@/components/InstallTabs';
import { TerminalPreview } from '@/components/TerminalPreview';

const FEATURES = [
 {n:'01',icon:Cpu,title:'Find the process. Find its project.',cmd:'devtop ports',desc:'Map listening ports to the process, command and project directory behind them.'},
 {n:'02',icon:RotateCcw,title:'Stop it. Bring it back clean.',cmd:'devtop restart 3000',desc:'Restart a stuck development server with its captured command and working directory.'},
 {n:'03',icon:Box,title:'Docker without the context switch.',cmd:'devtop docker',desc:'Inspect and control local containers through the Docker Engine API.'},
 {n:'04',icon:Radio,title:'Keep the useful logs in view.',cmd:'devtop logs',desc:'Follow process and container output in a focused terminal view.'},
 {n:'05',icon:Network,title:'See what local services send.',cmd:'devtop proxy',desc:'Inspect local HTTP traffic, response codes, headers and request timing.'},
 {n:'06',icon:FileWarning,title:'Catch workspace drift early.',cmd:'devtop workspace',desc:'Surface environment-file mismatches and configuration collisions.'},
 {n:'07',icon:GitBranch,title:'Know which repo needs attention.',cmd:'devtop git',desc:'Review branch state, working-tree changes and unpushed work.'},
 {n:'08',icon:HardDrive,title:'Find the space your builds consume.',cmd:'devtop clean',desc:'Locate heavyweight build folders and reclaim space deliberately.'},
 {n:'09',icon:Activity,title:'Check the network around your stack.',cmd:'devtop network',desc:'Run local network and DNS diagnostics without leaving your workspace.'},
 {n:'10',icon:Layers,title:'Bring a whole stack up together.',cmd:'devtop stack',desc:'Use .devtop.toml profiles to coordinate local services and containers.'},
];
export default function HomePage(){return <main className="site-shell">
 <Navbar/>
 <section className="hero-wrap"><div className="hero-grid"><div className="hero-copy">
  <div className="eyebrow"><i/> THE LOCAL DEV WORKBENCH <span/> RUST / TUI</div>
  <h1>Stop chasing<br/><em>your own</em><br/>development stack.</h1>
  <p className="hero-lede">Ports, processes, containers, logs and local traffic — one command-driven workspace, right where you already build.</p>
  <div className="hero-actions"><a className="button-primary" href="#download">Get DevTop <ArrowRight size={17}/></a><Link className="button-quiet" href="/docs">Read the field guide <ArrowUpRight size={16}/></Link></div>
  <div className="hero-facts"><span>01 / LOCAL FIRST</span><span>02 / KEYBOARD LED</span><span>03 / RUST BUILT</span></div>
 </div><div className="hero-visual"><div className="visual-top"><span>DEVTOP / LIVE WORKSPACE</span><b><i/> READY STATE</b></div><TerminalPreview/><div className="visual-foot"><span>NO CLOUD ACCOUNT</span><span>NO PROJECT AGENT</span><span>YOUR MACHINE, YOUR RULES</span></div></div></div>
 <div className="hero-bottom"><span>BUILT FOR THE MOMENT YOUR LOCALHOST GETS MESSY</span><span>SCROLL TO EXPLORE ↓</span></div></section>
 <section className="manifesto"><div className="section-index">A / THE PROBLEM</div><div><p className="kicker">TOO MANY TABS. TOO MUCH GUESSWORK.</p><h2>Your terminal is already home.<br/><span>Your tooling should be too.</span></h2></div><p className="manifesto-note">DevTop brings the everyday jobs of local development into one navigable interface. Find what owns a port, restart a process, inspect a container, follow logs and understand your workspace without stitching together five separate tools.</p></section>
 <section id="features" className="capabilities"><div className="section-heading"><div><div className="section-index">B / THE TOOLKIT</div><h2>Ten ways to<br/><em>get unstuck.</em></h2></div><p>Each module has a job. No dashboard theatre. No decorative metrics. Just the controls you reach for when development gets tangled.</p></div>
 <div className="feature-list">{FEATURES.map(f=>{const Icon=f.icon;return <article className="feature-row" key={f.n}><span className="feature-number">{f.n}</span><span className="feature-icon"><Icon size={21}/></span><div className="feature-copy"><h3>{f.title}</h3><p>{f.desc}</p></div><code>{f.cmd}</code><ArrowUpRight className="feature-arrow" size={18}/></article>})}</div></section>
 <section className="command-band"><div className="section-index">C / THE INTERACTION</div><div><p className="kicker">LESS CLICKING. MORE DOING.</p><h2>Search it.<br/>Kill it. <em>Restart it.</em></h2><p className="command-description">A keyboard-first interface built around direct actions and clear feedback. Move through views, filter what matters, and act on the process or service you came for.</p></div><div className="command-stack">{[['01','search :3000','LOCATE'],['02','kill 3000','STOP'],['03','restart 3000','RECOVER'],['04','logs --follow','OBSERVE']].map(x=><div key={x[0]}><span>{x[0]}</span><code>{x[1]}</code><b>{x[2]}</b></div>)}</div></section>
 <section id="download" className="download-section"><div className="download-heading"><div><div className="section-index">D / GET THE BUILD</div><h2>One download.<br/><em>Your platform.</em></h2></div><p>Choose your operating system. The release contains standalone builds — you do not need to clone the repository or install Rust.</p></div><InstallTabs/><div className="platform-strip"><div><span>01 / WINDOWS</span><b>Windows 10 / 11 · x64</b><small>Guided setup · user PATH · Start Menu</small></div><div><span>02 / MACOS</span><b>Intel + Apple Silicon · universal</b><small>One disk image · package installer</small></div><div><span>03 / LINUX</span><b>Linux · x86_64</b><small>Portable single-file AppImage</small></div></div></section>
 <section className="closing"><Zap size={22}/><p>YOUR PROJECTS ARE COMPLEX ENOUGH.</p><h2>Make local development<br/><em>feel under control.</em></h2><Link href="/docs">Explore the documentation <ArrowRight size={16}/></Link></section>
 <footer className="footer"><Link href="/" className="footer-brand"><span>DT</span> DEVTOP</Link><span>LOCAL DEVELOPMENT, UNDER CONTROL.</span><span>RUST · MIT LICENSE</span></footer>
 </main>}
