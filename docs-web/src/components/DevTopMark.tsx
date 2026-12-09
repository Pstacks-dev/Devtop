import type { SVGProps } from 'react';

export function DevTopMark({ className, ...props }: SVGProps<SVGSVGElement>) {
  return (
    <svg viewBox="0 0 48 48" fill="none" aria-hidden="true" className={className} {...props}>
      <path d="M24 2.8 44 14.3v19.4L24 45.2 4 33.7V14.3L24 2.8Z" fill="#294537"/>
      <path d="m13.2 15.2 9.1 8.8-9.1 8.8" stroke="#D6E36A" strokeWidth="4.1" strokeLinecap="square" strokeLinejoin="miter"/>
      <path d="M24.7 32.8h10.1" stroke="#D65C3C" strokeWidth="4.1" strokeLinecap="square"/>
      <path d="M24 2.8 44 14.3v5.1L24 8 4 19.4v-5.1L24 2.8Z" fill="#D6E36A" fillOpacity=".22"/>
    </svg>
  );
}