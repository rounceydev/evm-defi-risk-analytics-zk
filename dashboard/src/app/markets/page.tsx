"use client";

import { useEffect, useState } from "react";
import { apiGet } from "@/lib/api";

type Market = {
  asset_id: string;
  symbol: string;
  price_usd_1e8: string;
  status: string;
  observed_at: string;
};

export default function MarketsPage() {
  const [items, setItems] = useState<Market[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    apiGet<{ items: Market[] }>("/api/v1/markets")
      .then((body) => setItems(body.items))
      .catch((err: Error) => setError(err.message));
  }, []);

  return (
    <section className="space-y-4">
      <h2 className="text-2xl font-semibold">Markets</h2>
      <p className="max-w-3xl text-sm leading-6 text-zinc-400">
        Prices are shown only after an oracle observation is stored. A failed or stale oracle is not replaced
        with an unrelated price.
      </p>
      {error ? <p className="text-sm text-amber-300">{error}</p> : null}
      {items.length === 0 ? (
        <div className="rounded-lg border border-dashed border-zinc-700 p-8 text-sm text-zinc-400">
          No oracle snapshots are loaded.
        </div>
      ) : (
        <table className="w-full text-left text-sm">
          <thead className="text-zinc-400">
            <tr>
              <th className="py-2">Asset</th>
              <th>Price 1e8</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {items.map((item) => (
              <tr key={item.asset_id} className="border-t border-zinc-800">
                <td className="py-2">{item.symbol}</td>
                <td className="font-mono">{item.price_usd_1e8}</td>
                <td>{item.status}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
