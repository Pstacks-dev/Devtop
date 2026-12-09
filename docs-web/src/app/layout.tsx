import type { Metadata } from 'next';
import { IBM_Plex_Mono, Space_Grotesk, Inter } from 'next/font/google';
import './globals.css';

const spaceGrotesk = Space_Grotesk({
  subsets: ['latin'],
  variable: '--font-display',
  weight: ['500', '600', '700'],
});

const inter = Inter({
  subsets: ['latin'],
  variable: '--font-sans',
});

const ibmPlexMono = IBM_Plex_Mono({
  subsets: ['latin'],
  variable: '--font-mono',
  weight: ['400', '500', '600'],
});

export const metadata: Metadata = {
  title: 'DevTop — Local Development, Under Control',
  description:
    'A terminal-native developer workbench for managing ports, processes, Docker, project diagnostics, builds, tests, network checks and local workflows on Windows, macOS and Linux.',
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html
      lang="en"
      className={`scroll-smooth ${spaceGrotesk.variable} ${inter.variable} ${ibmPlexMono.variable}`}
    >
      <body className="min-h-screen bg-[#F6F4EF] font-sans text-[#23201C] antialiased selection:bg-[#C84B31]/20 selection:text-[#9A3412]">
        {children}
      </body>
    </html>
  );
}
