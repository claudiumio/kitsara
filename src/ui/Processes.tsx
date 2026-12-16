import { useMemo, useState } from "react";
import type { Snapshot } from "../types";
import { memory, percent } from "../types";
import { Icon } from "./icons";

type Sort = "cpu" | "memory" | "name";

const SORTS: { id: Sort; label: string }[] = [
  { id: "cpu", label: "Most CPU" },
  { id: "memory", label: "Most memory" },
  { id: "name", label: "Name" },
];

export default function Processes({ snapshot }: { snapshot: Snapshot }) {
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<Sort>("cpu");

  const rows = useMemo(() => {
    const q = query.trim().toLowerCase();
    const filtered = snapshot.processes.filter(
      (proc) => !q || proc.name.toLowerCase().includes(q) || String(proc.pid).includes(q),
    );
    return [...filtered].sort((a, b) => {
      if (sort === "cpu") return b.cpuPct - a.cpuPct;
      if (sort === "memory") return b.memoryBytes - a.memoryBytes;
      return a.name.localeCompare(b.name, "en", { sensitivity: "base" });
    });
  }, [snapshot.processes, query, sort]);

  const maxCpu = useMemo(() => rows.reduce((max, proc) => Math.max(max, proc.cpuPct), 10), [rows]);

  return (
    <div>
      <div className="flex items-end gap-5 border-b border-line">
        <div role="tablist" aria-label="Sort processes" className="flex items-end gap-5">
          {SORTS.map((item) => {
            const active = sort === item.id;
            return (
              <button
                key={item.id}
                role="tab"
                aria-selected={active}
                onClick={() => setSort(item.id)}
                className={`-mb-px border-b-2 pb-2 text-[12.5px] ${
                  active
                    ? "border-vermilion font-medium text-ink"
                    : "border-transparent text-muted hover:text-ink"
                }`}
              >
                {item.label}
              </button>
            );
          })}
        </div>
        <label className="-mb-px ml-auto flex w-56 items-center gap-2 border-b-2 border-transparent pb-2 transition-colors focus-within:border-vermilion">
          <Icon name="search" className="h-3.5 w-3.5 shrink-0 text-faint" />
          <input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Filter by name or PID"
            aria-label="Filter processes by name or PID"
            className="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-faint"
          />
        </label>
      </div>

      <div className="mt-3 flex items-center justify-end">
        <span className="font-mono text-[10px] tabular-nums text-faint">
          {rows.length} of {snapshot.processTotal} processes
        </span>
      </div>

      <div className="mt-3 grid h-8 grid-cols-[minmax(0,1fr)_170px_78px] items-center border-b border-line-strong text-[11px] text-faint">
        <span>Process</span>
        <span className="text-right">CPU now</span>
        <span className="text-right">Memory</span>
      </div>

      {rows.length === 0 ? (
        <div className="border-b border-line py-8 text-center text-[12.5px] text-muted">
          No processes match this search.
        </div>
      ) : (
        rows.map((proc) => (
          <div
            key={proc.pid}
            className="cv-row grid h-[38px] grid-cols-[minmax(0,1fr)_170px_78px] items-center border-b border-line text-[12.5px]"
          >
            <span className="flex min-w-0 items-baseline gap-2 pr-4">
              <span className="truncate font-medium text-ink">{proc.name}</span>
              <span className="shrink-0 font-mono text-[10px] text-faint">{proc.pid}</span>
            </span>
            <span className="flex items-center justify-end gap-2.5">
              <span className="h-[2px] w-[84px] bg-track">
                <span
                  className="meter-fill block h-full w-full"
                  style={{
                    transform: `scaleX(${Math.min(1, proc.cpuPct / maxCpu)})`,
                    background: proc.cpuPct >= 10 ? "var(--color-vermilion)" : "rgba(242, 234, 219, 0.5)",
                  }}
                />
              </span>
              <span
                className="w-[50px] text-right text-[15px] font-semibold leading-none tabular-nums"
                style={{ color: proc.cpuPct >= 10 ? "var(--color-vermilion)" : "var(--color-ink)" }}
              >
                {percent(proc.cpuPct)}
              </span>
            </span>
            <span className="text-right font-mono text-[10.5px] tabular-nums text-faint">
              {memory(proc.memoryBytes)}
            </span>
          </div>
        ))
      )}

      <p className="mt-4 max-w-[68ch] text-[11.5px] leading-relaxed text-muted">
        macOS doesn't expose per-app GPU usage. Percentages above 100% mean a process is using several
        cores at the same time.
      </p>
    </div>
  );
}
