"use client";

import { useState } from "react";
import { useAccount, useConnect, useSignMessage } from "wagmi";
import { apiPost } from "@/lib/api";

export default function SettingsPage() {
  const { address: connected } = useAccount();
  const { connect, connectors } = useConnect();
  const { signMessageAsync } = useSignMessage();
  const [address, setAddress] = useState("");
  const [kind, setKind] = useState("health_factor_below");
  const [message, setMessage] = useState("Watch-only mode never requests a seed phrase or private key.");

  async function connectWalletFallback() {
    const ethereum = (window as Window & { ethereum?: { request: (args: { method: string }) => Promise<string[]> } }).ethereum;
    if (!ethereum) {
      setMessage("No injected wallet was found. You can still paste a public address to watch.");
      return;
    }
    const accounts = await ethereum.request({ method: "eth_requestAccounts" });
    setAddress(accounts[0] ?? "");
    setMessage("Connected for watch-only monitoring. No transaction was submitted.");
  }

  async function signIn() {
    if (!connected) {
      setMessage("Connect a wallet before signing in.");
      return;
    }
    try {
      const nonce = await apiPost<{ nonce: string; domain: string; uri: string; statement: string }>(
        "/api/v1/auth/nonce",
        {},
      );
      const issuedAt = new Date().toISOString();
      const siwe = `${nonce.domain} wants you to sign in with your Ethereum account:
${connected}

${nonce.statement}

URI: ${nonce.uri}
Version: 1
Chain ID: 31337
Nonce: ${nonce.nonce}
Issued At: ${issuedAt}`;
      const signature = await signMessageAsync({ message: siwe });
      await apiPost("/api/v1/auth/verify", { message: siwe, signature });
      setMessage("Signed in. Session cookie stored. No transaction was submitted.");
    } catch (err) {
      setMessage(err instanceof Error ? err.message : "Sign-in failed");
    }
  }

  async function createAlert() {
    try {
      await apiPost("/api/v1/alerts", {
        kind,
        threshold: { health_factor: "1000000000000000000" },
        cooldown_secs: 300,
      });
      setMessage("Alert rule stored.");
    } catch (err) {
      setMessage(err instanceof Error ? err.message : "Alert creation failed. Sign in first.");
    }
  }

  return (
    <section className="space-y-4">
      <h2 className="text-2xl font-semibold">Settings</h2>
      <div className="flex flex-wrap gap-3">
        <button
          className="rounded bg-zinc-100 px-4 py-2 text-sm font-medium text-zinc-950"
          onClick={() => {
            const connector = connectors[0];
            if (connector) connect({ connector });
            else void connectWalletFallback();
          }}
        >
          Connect wallet
        </button>
        <button className="rounded border border-zinc-700 px-4 py-2 text-sm" onClick={signIn}>
          Sign in with Ethereum
        </button>
      </div>
      <p className="text-sm text-zinc-400">Wagmi account: {connected ?? "not connected"}</p>
      <label className="block text-sm">
        Watch address
        <input
          className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2 font-mono"
          value={address}
          onChange={(event) => setAddress(event.target.value)}
          placeholder="0x..."
        />
      </label>
      <label className="block text-sm">
        Alert kind
        <input
          className="mt-1 w-full rounded border border-zinc-700 bg-zinc-900 px-3 py-2"
          value={kind}
          onChange={(event) => setKind(event.target.value)}
        />
      </label>
      <button className="rounded border border-zinc-700 px-4 py-2 text-sm" onClick={createAlert}>
        Create alert rule
      </button>
      <p className="text-sm text-zinc-400">{message}</p>
    </section>
  );
}
