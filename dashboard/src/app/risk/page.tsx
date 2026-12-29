"use client";

import { useState } from "react";
import { Bar, BarChart, ResponsiveContainer, XAxis, YAxis } from "recharts";
import { z } from "zod";
import { apiPost } from "@/lib/api";

const reportSchema = z.object({
  classification: z.string(),
  overall_score: z.number().nullable(),
  health_factor: z.string().nullable(),
  data_quality: z.string(),
  notes: z.array(z.string()),
  categories: z
    .array(z.object({ category: z.string(), score: z.number() }))
    .optional(),
});

type Report = z.infer<typeof reportSchema>;

export default function RiskPage() {
  const [report, setReport] = useState<Report | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function calculate() {
    setLoading(true);
    setError(null);
    try {
      const raw = await apiPost<unknown>("/api/v1/risk/calculate", {
        prices_complete: true,
        prices_stale: false,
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
      setReport(reportSchema.parse(raw));
    } catch (err) {
      setError(err instanceof Error ? err.message : "calculation failed");
    } finally {
      setLoading(false);
    }
  }

  return (
    <section className="space-y-4">
      <h2 className="text-2xl font-semibold">Risk analytics</h2>
      <p className="max-w-3xl text-sm leading-6 text-zinc-400">
        The button sends an explicitly labelled calculation request. The resulting score follows the
        documented model and is not a statement that any protocol is solvent or audited.
      </p>
      <button
        className="rounded bg-zinc-100 px-4 py-2 text-sm font-medium text-zinc-950 disabled:opacity-50"
        onClick={calculate}
        disabled={loading}
      >
        {loading ? "Calculating" : "Calculate labelled fixture"}
      </button>
      {error ? <p className="text-sm text-amber-300">{error}</p> : null}
      {report ? (
        <dl className="grid gap-3 rounded-lg border border-zinc-800 p-4 text-sm md:grid-cols-2">
          <div>
            <dt className="text-zinc-500">Classification</dt>
            <dd>{report.classification}</dd>
          </div>
          <div>
            <dt className="text-zinc-500">Score</dt>
            <dd>{report.overall_score ?? "unavailable"}</dd>
          </div>
          <div>
            <dt className="text-zinc-500">Health factor</dt>
            <dd className="break-all font-mono">{report.health_factor}</dd>
          </div>
          <div>
            <dt className="text-zinc-500">Data quality</dt>
            <dd>{report.data_quality}</dd>
          </div>
        </dl>
      ) : (
        <p className="text-sm text-zinc-500">No calculation has been run in this session.</p>
      )}
      {report?.categories ? (
        <div className="h-64 rounded-lg border border-zinc-800 p-2">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={report.categories}>
              <XAxis dataKey="category" hide />
              <YAxis domain={[0, 100]} />
              <Bar dataKey="score" fill="#e4e4e7" />
            </BarChart>
          </ResponsiveContainer>
        </div>
      ) : null}
    </section>
  );
}
