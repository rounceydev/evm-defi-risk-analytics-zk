"use client";

import { useEffect, useState } from "react";
import { apiGet, apiPost } from "@/lib/api";

type Scenario = { id: string; name: string; description: string };
type Result = {
  simulated_health_factor: string;
  estimated_loss_usd: string;
  became_liquidatable: boolean;
  assumptions: string[];
};

export default function StressPage() {
  const [scenarios, setScenarios] = useState<Scenario[]>([]);
  const [selected, setSelected] = useState("mkt-20");
  const [result, setResult] = useState<Result | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    apiGet<Scenario[]>("/api/v1/stress-tests/scenarios")
      .then(setScenarios)
      .catch((err: Error) => setError(err.message));
  }, []);

  async function run() {
    setError(null);
    try {
      const response = await apiPost<{ result: Result }>("/api/v1/stress-tests", {
        scenario_id: selected,
        positions: [
          {
            collateral_amount: "1000000000000000000",
            debt_amount: "500000000000000000",
            decimals: 18,
            price_usd_1e8: "200000000000",
            liquidation_threshold_bps: 8000,
            ltv_bps: 7500,
          },
        ],
      });
      setResult(response.result);
    } catch (err) {
      setError(err instanceof Error ? err.message : "stress test failed");
    }
  }

  return (
    <section className="space-y-4">
      <h2 className="text-2xl font-semibold">Stress testing</h2>
      <p className="max-w-3xl text-sm leading-6 text-zinc-400">
        Scenarios are simulations. They are not forecasts of future prices or liquidations.
      </p>
      <div className="flex flex-wrap gap-3">
        <label className="text-sm">
          Scenario
          <select
            className="ml-2 rounded border border-zinc-700 bg-zinc-900 px-2 py-1"
            value={selected}
            onChange={(event) => setSelected(event.target.value)}
          >
            {scenarios.map((scenario) => (
              <option key={scenario.id} value={scenario.id}>
                {scenario.name}
              </option>
            ))}
          </select>
        </label>
        <button className="rounded bg-zinc-100 px-4 py-2 text-sm font-medium text-zinc-950" onClick={run}>
          Run simulation
        </button>
      </div>
      {error ? <p className="text-sm text-amber-300">{error}</p> : null}
      {result ? (
        <div className="rounded-lg border border-zinc-800 p-4 text-sm">
          <p>Simulated health factor: {result.simulated_health_factor}</p>
          <p>Estimated loss (USD 1e8 units): {result.estimated_loss_usd}</p>
          <p>Became liquidatable: {result.became_liquidatable ? "yes" : "no"}</p>
          <ul className="mt-3 list-disc pl-5 text-zinc-400">
            {result.assumptions.map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        </div>
      ) : null}
    </section>
  );
}
