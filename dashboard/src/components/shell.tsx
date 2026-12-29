import Link from "next/link";

const links = [
  ["Overview", "/"],
  ["Positions", "/positions"],
  ["Risk", "/risk"],
  ["Stress", "/stress"],
  ["Proofs", "/proofs"],
  ["Markets", "/markets"],
  ["Settings", "/settings"],
];

export function Shell({ children }: { children: React.ReactNode }) {
  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-100">
      <header className="border-b border-zinc-800 px-6 py-4">
        <div className="mx-auto flex max-w-6xl items-center justify-between gap-4">
          <div>
            <p className="text-xs uppercase tracking-[0.2em] text-zinc-500">EVM DeFi risk</p>
            <h1 className="text-lg font-semibold">Analytics and proof verification</h1>
          </div>
          <nav className="flex flex-wrap gap-3 text-sm text-zinc-300">
            {links.map(([label, href]) => (
              <Link key={href} href={href} className="hover:text-white">
                {label}
              </Link>
            ))}
          </nav>
        </div>
      </header>
      <main className="mx-auto max-w-6xl px-6 py-8">{children}</main>
    </div>
  );
}
