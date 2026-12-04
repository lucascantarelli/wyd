import Link from "next/link";

import { ThemeToggle } from "@/app/_components/theme-toggle";

import "./globals.css";

export const metadata = {
  title: {
    default: "WYD 1.0.0 — Portal",
    template: "%s · WYD 1.0.0",
  },
  description: "Portal do WYD 1.0.0: conta, notícias, rankings, WYDpedia, armaria e mercado.",
};

export default function RootLayout({ children }) {
  return (
    <html lang="pt-BR" data-theme="dark" suppressHydrationWarning>
      <body>
        <header className="site-header">
          <Link className="brand" href="/">
            <span className="brand-mark" aria-hidden="true">
              W
            </span>
            <span className="brand-text">
              WYD <small>1.0.0</small>
            </span>
          </Link>
          <nav className="site-nav" aria-label="Navegação principal">
            <Link href="/noticias">Notícias</Link>
            <Link href="/rankings">Rankings</Link>
            <Link href="/wydpedia">WYDpedia</Link>
            <Link href="/atlas">Atlas</Link>
            <Link href="/mercado">Mercado</Link>
            <Link href="/download">Download</Link>
            <Link href="/login">Entrar</Link>
            <Link href="/cadastro">Criar conta</Link>
          </nav>
          <ThemeToggle />
        </header>
        {children}
        <footer className="site-footer">
          <span>WYD 1.0.0 · portal de conta</span>
          <span>sessão httpOnly · revogável no servidor</span>
        </footer>
      </body>
    </html>
  );
}
