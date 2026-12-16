import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { LicenseStatus } from "../types";
import { LICENSE_COLOR, LICENSE_LABEL, licenseExpiry } from "../types";
import { HeroIcon } from "./icons";

interface Props {
  status: LicenseStatus;
  onChanged: (status: LicenseStatus) => void;
}

function planLabel(plan: string | null): string {
  if (!plan) return "Pro";
  return plan.charAt(0).toUpperCase() + plan.slice(1);
}

export function LicensePanel({ status, onChanged }: Props) {
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState<"activate" | "remove" | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function activate() {
    const trimmed = key.trim();
    if (!trimmed) {
      setError("Paste your key before activating.");
      return;
    }
    setBusy("activate");
    setError(null);
    try {
      const next = await invoke<LicenseStatus>("activate_license", { key: trimmed });
      onChanged(next);
      setKey("");
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(null);
    }
  }

  async function remove() {
    setBusy("remove");
    setError(null);
    try {
      const next = await invoke<LicenseStatus>("remove_license");
      onChanged(next);
      setKey("");
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(null);
    }
  }

  const color = LICENSE_COLOR[status.state];

  return (
    <div className="max-w-[600px]">
      <p className="flex items-center gap-1.5 text-[12px] text-muted">
        <HeroIcon name="key" className="h-3.5 w-3.5 text-faint" />
        License
      </p>
      <h2 className="mt-2 text-[20px] font-semibold leading-none tracking-[-0.02em] text-ink">Kitsara for this Mac</h2>
      <p className="mt-2 max-w-[58ch] text-[12px] leading-relaxed text-muted">
        A license unlocks cores, processes, sensors and energy. Without one, Kitsara shows the general temperature only.
      </p>

      <div className="mt-5 border border-line bg-panel px-4 py-4">
        <div className="flex items-center gap-2">
          <span className="inline-block h-[6px] w-[6px] rounded-full" style={{ background: color }} />
          <span className="font-mono text-[10px] font-semibold uppercase tracking-[0.12em]" style={{ color }}>
            {LICENSE_LABEL[status.state]}
          </span>
          {status.state === "active" && status.expiresAt === null && (
            <span className="ml-auto font-mono text-[9.5px] uppercase tracking-[0.1em] text-faint">lifetime</span>
          )}
        </div>

        {status.state === "active" && (
          <div className="mt-2 space-y-0.5 text-[12px] leading-relaxed text-muted">
            {status.email && <p className="select-text">{status.email}</p>}
            <p>
              {planLabel(status.plan)} plan
              {status.expiresAt !== null && (
                <>
                  {" · "}
                  expires on {licenseExpiry(status.expiresAt)}
                  {status.daysLeft !== null && ` (${status.daysLeft} ${status.daysLeft === 1 ? "day" : "days"} left)`}
                </>
              )}
            </p>
          </div>
        )}

        {status.state === "expired" && (
          <p className="mt-2 text-[12px] leading-relaxed text-muted">
            {status.expiresAt !== null ? `Expired on ${licenseExpiry(status.expiresAt)}. ` : ""}
            The current version keeps working; renewing unlocks upcoming updates.
          </p>
        )}

        {status.state === "invalid" && (
          <p className="mt-2 text-[12px] leading-relaxed text-muted">
            The key saved on this Mac doesn't match. Activate again with the full key.
          </p>
        )}

        {status.state === "none" && (
          <p className="mt-2 text-[12px] leading-relaxed text-muted">
            This Mac doesn't have a license yet. Without one, Kitsara shows only the general temperature.
          </p>
        )}
      </div>

      <label htmlFor="license-key" className="mt-5 block text-[12px] text-muted">
        Activation key
      </label>
      <textarea
        id="license-key"
        value={key}
        onChange={(event) => setKey(event.target.value)}
        rows={3}
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        placeholder="KITSARA1.…"
        className="mt-2 w-full resize-none border border-line bg-panel px-3 py-2.5 font-mono text-[11px] leading-relaxed text-ink placeholder:text-faint focus:border-vermilion focus:outline-none"
      />

      {error && <p className="mt-2 text-[12px] font-medium text-critico">{error}</p>}

      <div className="mt-4 flex items-center gap-2.5">
        <button
          onClick={activate}
          disabled={busy !== null}
          className="pressable h-9 bg-vermilion px-5 text-[12.5px] font-semibold text-[#170b08] hover:bg-vermilion-deep hover:text-ink disabled:opacity-50"
        >
          {busy === "activate" ? "Checking…" : "Activate"}
        </button>
        {status.state !== "none" && (
          <button
            onClick={remove}
            disabled={busy !== null}
            className="pressable h-9 border border-line-strong px-4 text-[12.5px] font-medium text-muted hover:border-ink hover:text-ink disabled:opacity-50"
          >
            {busy === "remove" ? "Removing…" : "Remove from this Mac"}
          </button>
        )}
      </div>

      <p className="mt-5 max-w-[52ch] text-[11.5px] leading-relaxed text-faint">
        The key is checked here on your Mac, with no internet. Keep the email you used at purchase: that's how you
        recover your license.
      </p>
    </div>
  );
}
