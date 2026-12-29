"use client";

import { useState } from "react";
import { apiGet, apiPost } from "@/lib/api";

type Portfolio = { id: string; name: string };
type Position = { id: string; wallet: string; market_id: string };

export default function PositionsPage() {
  const [name, setName] = useState("Watched portfolio");
  const [portfolios, setPortfolios] = useState<Portfolio[]>([]);
  const [positions, setPositions] = useState<Position[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function load() {
    setError(null);
    try {
      const rows = await apiGet<Portfolio[]>("/api/v1/portfolios");
      setPortfolios(rows);
      if (rows[0]) {
        setPositions(await apiGet<Position[]>(`/api/v1/portfolios/${rows[0].id}/positions`));
      } else {
        setPositions([]);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "Unable to load positions");
    }
  }

  async function createPortfolio() {
    setError(null);
    try {
      await apiPost("/api/v1/portfolios", { name });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Create failed. Sign in from Settings first.");
    }
  }

  return (
    <section className="space-y-4">
      <h2 className="text-2xl font-semibold">Position explorer</h2>
      <p className="max-w-3xl text-sm leading-6 text-zinc-400">
        Positions appear after a wallet is watched and the indexer or a protocol adapter stores them.
        Empty results are not replaced with demonstration balances.
      </p>
      <div className="flex flex-wrap gap-3">
        <input
          className="rounded border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm"
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <button className="rounded bg-zinc-100 px-4 py-2 text-sm font-medium text-zinc-950" onClick={createPortfolio}>
          Create portfolio
        </button>
        <button className="rounded border border-zinc-700 px-4 py-2 text-sm" onClick={load}>
          Refresh
        </button>
      </div>
      {error ? <p className="text-sm text-amber-300">{error}</p> : null}
      <p className="text-sm text-zinc-400">Portfolios: {portfolios.length}</p>
      {positions.length === 0 ? (
        <div className="rounded-lg border border-dashed border-zinc-700 p-8 text-sm text-zinc-400">
          No indexed positions are loaded. Sign in, create a portfolio, and attach a watch-only address.
        </div>
      ) : (
        <ul className="space-y-2 text-sm">
          {positions.map((position) => (
            <li key={position.id} className="rounded border border-zinc-800 p-3 font-mono">
              {position.wallet} · {position.market_id}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
