'use client';

import { useEffect, useRef } from 'react';

export function CustomCursor() {
  const cursorRef = useRef<HTMLDivElement>(null);
  const dotRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const finePointer = window.matchMedia('(pointer: fine)').matches;
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (!finePointer || reducedMotion) return;

    const cursor = cursorRef.current;
    const dot = dotRef.current;
    if (!cursor || !dot) return;

    let frame = 0;
    let x = -100, y = -100, targetX = x, targetY = y;
    const move = (event: PointerEvent) => {
      targetX = event.clientX;
      targetY = event.clientY;
      dot.style.transform = `translate3d(${targetX}px, ${targetY}px, 0)`;
      if (!frame) frame = requestAnimationFrame(render);
    };
    const render = () => {
      x += (targetX - x) * 0.16;
      y += (targetY - y) * 0.16;
      cursor!.style.transform = `translate3d(${x}px, ${y}px, 0)`;
      if (Math.abs(targetX - x) + Math.abs(targetY - y) > 0.2) {
        frame = requestAnimationFrame(render);
      } else frame = 0;
    };
    const hover = (event: PointerEvent) => {
      const target = event.target as HTMLElement | null;
      cursor!.classList.toggle('cursor-hover', !!target?.closest('a,button,[role="button"],input,select,textarea'));
    };
    const down = () => cursor!.classList.add('cursor-down');
    const up = () => cursor!.classList.remove('cursor-down');
    const leave = () => cursor!.classList.add('cursor-hidden');
    const enter = () => cursor!.classList.remove('cursor-hidden');

    window.addEventListener('pointermove', move);
    window.addEventListener('pointerover', hover);
    window.addEventListener('pointerdown', down);
    window.addEventListener('pointerup', up);
    document.addEventListener('pointerleave', leave);
    document.addEventListener('pointerenter', enter);
    return () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerover', hover);
      window.removeEventListener('pointerdown', down);
      window.removeEventListener('pointerup', up);
      document.removeEventListener('pointerleave', leave);
      document.removeEventListener('pointerenter', enter);
      if (frame) cancelAnimationFrame(frame);
    };
  }, []);

  return (
    <div className="custom-cursor-layer" aria-hidden="true">
      <div ref={cursorRef} className="custom-cursor-ring" />
      <div ref={dotRef} className="custom-cursor-dot" />
    </div>
  );
}
