'use client';

import { useRef } from 'react';
import type { PointerEvent as ReactPointerEvent } from 'react';
import Link from 'next/link';
import { ArrowUpRight, Command, Terminal } from 'lucide-react';
import { DevTopMark } from '@/components/DevTopMark';

const commands = [
  { command: 'devtop doctor', output: 'workspace checks passed', tone: 'lime' },
  { command: 'devtop ports', output: '3 services mapped to projects', tone: 'orange' },
  { command: 'devtop speed', output: 'network diagnostics complete', tone: 'lime' },
];

export function CinematicFooter() {
  const sceneRef = useRef<HTMLDivElement>(null);

  const moveScene = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.pointerType !== 'mouse' && event.pointerType !== 'pen') return;
    const scene = sceneRef.current;
    if (!scene) return;

    const bounds = scene.getBoundingClientRect();
    const x = ((event.clientX - bounds.left) / bounds.width) * 2 - 1;
    const y = ((event.clientY - bounds.top) / bounds.height) * 2 - 1;
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    scene.dataset.cursorActive = 'true';

    scene.style.setProperty('--spot-x', `${(x + 1) * 50}%`);
    scene.style.setProperty('--spot-y', `${(y + 1) * 50}%`);
    scene.style.setProperty('--scene-shift-x', reducedMotion ? '0px' : `${x * 15}px`);
    scene.style.setProperty('--scene-shift-y', reducedMotion ? '0px' : `${y * 10}px`);
    scene.style.setProperty('--console-shift-x', reducedMotion ? '0px' : `${x * -8}px`);
    scene.style.setProperty('--console-shift-y', reducedMotion ? '0px' : `${y * -5}px`);
    scene.style.setProperty('--node-shift-x', reducedMotion ? '0px' : `${x * 11}px`);
    scene.style.setProperty('--node-shift-y', reducedMotion ? '0px' : `${y * 8}px`);
    scene.style.setProperty('--grid-shift-x', reducedMotion ? '0px' : `${x * -7}px`);
    scene.style.setProperty('--grid-shift-y', reducedMotion ? '0px' : `${y * -5}px`);
  };

  const resetScene = () => {
    const scene = sceneRef.current;
    if (!scene) return;
    delete scene.dataset.cursorActive;
    for (const property of [
      '--spot-x', '--spot-y', '--scene-shift-x', '--scene-shift-y',
      '--console-shift-x', '--console-shift-y', '--node-shift-x',
      '--node-shift-y', '--grid-shift-x', '--grid-shift-y',
    ]) scene.style.removeProperty(property);
  };

  return (
    <footer className="cinematic-footer">
      <div className="cinema-topline"><span>ONE TOOLCHAIN. YOUR ENTIRE LOCAL STACK.</span><span>DEVTOP / LOCAL FIRST</span></div>
      <div
        ref={sceneRef}
        className="cinema-scene cinema-system-scene"
        aria-label="Interactive DevTop command workspace. Move your cursor to shift the light and surrounding interface."
        onPointerMove={moveScene}
        onPointerLeave={resetScene}
      >
        <div className="system-grid" />
        <div className="system-halo system-halo-a" />
        <div className="system-halo system-halo-b" />
        <div className="system-camera">
          <div className="system-orbit orbit-one" />
          <div className="system-orbit orbit-two" />
          <div className="system-node node-ports"><span className="node-pulse" /><b>PORTS</b><small>3000 · 5173 · 8080</small></div>
          <div className="system-node node-services"><span className="node-pulse" /><b>SERVICES</b><small>3 RUNNING</small></div>
          <div className="system-node node-network"><span className="node-pulse" /><b>NETWORK</b><small>CONNECTED</small></div>
          <div className="system-console">
            <div className="console-bar"><span><i /><i /><i /></span><b><Command size={12} /> DEVTOP / WORKSPACE</b><small>LOCAL SESSION</small></div>
            <div className="console-body">
              <div className="console-path">~/projects/my-app <span>● main</span></div>
              {commands.map((item, index) => (
                <div className={`console-command command-${index + 1}`} key={item.command}>
                  <p><i>›</i> {item.command}</p>
                  <small className={item.tone}>{item.output}</small>
                </div>
              ))}
              <div className="console-ready"><span /> READY FOR THE NEXT COMMAND</div>
            </div>
            <div className="console-foot"><span>DEVTOP CLI</span><span>RUST · CROSS-PLATFORM</span><span>LOCAL ONLY</span></div>
          </div>
          <div className="system-label label-left">01 / INSPECT</div>
          <div className="system-label label-right">02 / TAKE ACTION</div>
        </div>
        <div className="cinema-caption"><span>YOUR WORKSPACE, IN SYNC</span><span>MOVE TO EXPLORE THE SYSTEM</span></div>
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
