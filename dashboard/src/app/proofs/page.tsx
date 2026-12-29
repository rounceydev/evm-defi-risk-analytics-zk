"use client";

import { useState } from "react";
import { apiGet, apiPost } from "@/lib/api";

type Proof = { id: string; status: string };

export default function ProofsPage() {
  const [proofs, setProofs] = useState<Proof[]>([]);
  const [message, setMessage] = useState<string | null>(null);

  async function refresh() {
    try {
      setProofs(await apiGet<Proof[]>("/api/v1/proofs"));
    } catch (err) {
      setMessage(err instanceof Error ? err.message : "Unable to load proofs");
    }
  }

  async function requestProof() {
    setMessage(null);
    try {
      const portfolios = await apiGet<Array<{ id: string }>>("/api/v1/portfolios");
      if (!portfolios[0]) {
        setMessage("Create a portfolio before requesting a proof.");
        return;
      }
      const created = await apiPost<{ id: string; status: string; proving: string }>("/api/v1/proofs", {
        portfolio_id: portfolios[0].id,
        authenticity_mode: 1,
        policy_id: "policy-default-v1",
      });
      setMessage(`${created.status}: ${created.proving}`);
      await refresh();
    } catch (err) {
      setMessage(err instanceof Error ? err.message : "Proof request failed. Sign in first.");
    }
  }

  return (
    <section className="space-y-4">
      <h2 className="text-2xl font-semibold">Zero-knowledge proofs</h2>
      <div className="rounded-lg border border-zinc-800 p-4 text-sm leading-6 text-zinc-300">
        <p>
          A completed proof of <span className="font-mono">collateralisation-threshold-v1</span> establishes
          that the guest program evaluated the committed portfolio and price witnesses and produced the public
          threshold result.
        </p>
        <p className="mt-3">
          It does not establish that those private inputs match a live on-chain portfolio unless an implemented
          authenticity mode independently authenticates them. Authenticated blockchain state proofs are not
          implemented. Mock proofs are rejected.
        </p>
        <p className="mt-3 text-zinc-400">
          Local Windows development cannot run the official SP1 prover. Proof jobs fail with that reason until
          a Linux or macOS prover with SP1 6.10.0 produces a real artifact.
        </p>
      </div>
      <div className="flex gap-3">
        <button className="rounded bg-zinc-100 px-4 py-2 text-sm font-medium text-zinc-950" onClick={requestProof}>
          Request proof
        </button>
        <button className="rounded border border-zinc-700 px-4 py-2 text-sm" onClick={refresh}>
          Refresh status
        </button>
      </div>
      {message ? <p className="text-sm text-amber-300">{message}</p> : null}
      <ul className="space-y-2 text-sm">
        {proofs.map((proof) => (
          <li key={proof.id} className="rounded border border-zinc-800 p-3 font-mono">
            {proof.id} · {proof.status}
          </li>
        ))}
      </ul>
    </section>
  );
}
