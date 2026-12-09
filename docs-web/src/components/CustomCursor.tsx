'use client';

import { useEffect, useRef } from 'react';

export function CustomCursor() {
  const ringRef = useRef<HTMLDivElement>(null);
  const dotRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!window.matchMedia('(pointer: fine)').matches) return;

    const ring = ringRef.current;
    const dot = dotRef.current;
    if (!ring || !dot) return;

    let frame = 0;
    let x = -100, y = -100, targetX = x, targetY = y;
    const move = (event: PointerEvent) => {
      targetX = event.clientX;
      targetY = event.clientY;
      dot.style.transform = `translate3d(${targetX}px, ${targetY}px, 0)`;
      if (!frame) frame = requestAnimationFrame(render);
    };
    const render = () => {
      x += (targetX - x) * 0.2;
      y += (targetY - y) * 0.2;
      ring!.style.transform = `translate3d(${x}px, ${y}px, 0)`;
      if (Math.abs(targetX - x) + Math.abs(targetY - y) > 0.15) {
        frame = requestAnimationFrame(render);
      } else frame = 0;
    };
    const hover = (event: PointerEvent) => {
      const target = event.target as HTMLElement | null;
      ring!.classList.toggle('cursor-hover', !!target?.closest('a,button,[role="button"],input,select,textarea'));
    };
    const down = () => ring!.classList.add('cursor-down');
    const up = () => ring!.classList.remove('cursor-down');
    const leave = () => ring!.classList.add('cursor-hidden');
    const enter = () => ring!.classList.remove('cursor-hidden');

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
      <div ref={ringRef} className="custom-cursor-ring" />
      <div ref={dotRef} className="custom-cursor-dot" />
    </div>
  );
}
