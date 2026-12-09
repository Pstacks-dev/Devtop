import Link from 'next/link';
import { ArrowUpRight, Command, Terminal } from 'lucide-react';
import { DevTopMark } from '@/components/DevTopMark';

const commands = [
  { text: 'devtop doctor', result: 'Workspace looks healthy', delay: '0s' },
  { text: 'devtop speed', result: 'Network test complete', delay: '1.5s' },
  { text: 'devtop ports', result: 'No port conflicts found', delay: '3s' },
];

export function CinematicFooter() {
  return (
    <footer className="cinematic-footer">
      <div className="cinema-topline"><span>THE WORK DOESN'T STOP AT THE TERMINAL</span><span>DEVTOP / BUILT FOR THE FLOW</span></div>
      <div className="cinema-scene" aria-label="Animated illustration of a developer typing DevTop commands on a laptop">
        <div className="cinema-grain" />
        <div className="cinema-glow cinema-glow-one" />
        <div className="cinema-glow cinema-glow-two" />
        <div className="cinema-camera">
          <div className="desk-line" />
          <div className="developer">
            <div className="developer-head"><span className="hair-shape" /></div>
            <div className="developer-neck" />
            <div className="developer-body" />
            <div className="developer-arm arm-left"><i /></div>
            <div className="developer-arm arm-right"><i /></div>
          </div>
          <div className="laptop">
            <div className="laptop-screen">
              <div className="screen-top"><span><i/><i/><i/></span><b>DEVTOP / TERMINAL</b><small>LOCAL SESSION</small></div>
              <div className="screen-content">
                <div className="screen-prompt">PS C:\\projects\\my-app</div>
                {commands.map((command) => (
                  <div className="typed-command" key={command.text} style={{ animationDelay: command.delay }}>
                    <p><span>›</span> {command.text}</p><small>{command.result}</small>
                  </div>
                ))}
                <div className="screen-caret" />
              </div>
            </div>
            <div className="laptop-base"><div className="keyboard-grid" /><div className="trackpad" /></div>
          </div>
          <div className="coffee-cup"><i /></div>
          <div className="desk-object desk-object-one" />
        </div>
        <div className="cinema-caption"><span>01 — FOCUS IN</span><span>ONE WORKSPACE. FEWER INTERRUPTIONS.</span><span>02 — COMMAND EXECUTED</span></div>
      </div>
      <div className="cinema-cta">
        <div className="cinema-brand"><DevTopMark className="cinema-mark" /><span>DEVTOP</span><small>LOCAL DEVELOPMENT, UNDER CONTROL.</small></div>
        <div className="cinema-copy"><p>YOUR NEXT COMMAND IS CLOSER.</p><h2>Get in the <em>flow.</em></h2><Link href="/#download">Get DevTop <ArrowUpRight size={17}/></Link></div>
        <div className="cinema-meta"><span><Command size={13}/> KEYBOARD FIRST</span><span><Terminal size={13}/> RUST POWERED</span><span>WINDOWS · MACOS · LINUX</span></div>
      </div>
      <div className="footer"><Link href="/" className="footer-brand"><DevTopMark className="footer-symbol" /> DEVTOP</Link><span>LOCAL DEVELOPMENT, UNDER CONTROL.</span><span>RUST · MIT LICENSE</span></div>
    </footer>
  );
}
