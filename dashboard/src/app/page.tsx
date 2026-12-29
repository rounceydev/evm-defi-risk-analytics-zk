import { apiGet } from "@/lib/api";

export const instant = false;

type Health = { status: string };
type Network = { chain_id: number; name: string; enabled: boolean; rpc_url?: string | null };

export default async function OverviewPage() {
  let live: Health | null = null;
  let networks: Network[] = [];
  let error: string | null = null;
  try {
    live = await apiGet<Health>("/health/live");
    networks = await apiGet<Network[]>("/api/v1/networks");
  } catch (err) {
    error = err instanceof Error ? err.message : "API unavailable";
  }

  return (
    <section className="space-y-6">
      <div>
        <h2 className="text-2xl font-semibold">Portfolio overview</h2>
        <p className="mt-2 max-w-3xl text-sm leading-6 text-zinc-400">
          This dashboard reads the local API. It does not invent balances, health factors, or proof
          statuses. If the API or database is unavailable, the page shows that state instead of sample money.
        </p>
      </div>
      {error ? (
        <div className="rounded-lg border border-amber-700 bg-amber-950/40 p-4 text-sm text-amber-100">
          API error: {error}. Start PostgreSQL and the API, then refresh.
        </div>
      ) : (
        <div className="grid gap-4 md:grid-cols-3">
          <Metric label="API" value={live?.status ?? "unknown"} />
          <Metric label="Configured networks" value={String(networks.length)} />
          <Metric label="Collateral" value="No snapshot" />
        </div>
      )}
      <div className="overflow-x-auto rounded-lg border border-zinc-800">
        <table className="w-full text-left text-sm">
          <thead className="bg-zinc-900 text-zinc-400">
            <tr>
              <th className="px-4 py-3">Network</th>
              <th className="px-4 py-3">Chain ID</th>
              <th className="px-4 py-3">RPC</th>
            </tr>
          </thead>
          <tbody>
            {networks.length === 0 ? (
              <tr>
                <td className="px-4 py-6 text-zinc-500" colSpan={3}>
                  No network configuration returned.
                </td>
              </tr>
            ) : (
              networks.map((network) => (
                <tr key={network.chain_id} className="border-t border-zinc-800">
                  <td className="px-4 py-3">{network.name}</td>
                  <td className="px-4 py-3 font-mono">{network.chain_id}</td>
                  <td className="px-4 py-3">{network.rpc_url ? "configured" : "not configured"}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function Metric({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-zinc-800 bg-zinc-900 p-4">
      <p className="text-xs uppercase tracking-wide text-zinc-500">{label}</p>
      <p className="mt-2 text-xl font-semibold">{value}</p>
    </div>
  );
}
