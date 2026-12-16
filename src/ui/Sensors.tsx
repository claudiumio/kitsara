import { useMemo, useState } from "react";
import type { SensorGroup, SensorReading, Snapshot } from "../types";
import { GROUP_LABEL, tempC, tempNumber } from "../types";
import { Icon } from "./icons";

const TEMP_MIN = 20;
const TEMP_SPAN = 90;

const SHORT_GROUP: Record<SensorGroup, string> = {
  Cpu: "Processor",
  Gpu: "GPU",
  Ssd: "SSD",
  Battery: "Battery",
  Board: "Board",
  Other: "Other",
};

const GROUPS: SensorGroup[] = ["Cpu", "Gpu", "Ssd", "Battery", "Board", "Other"];

function tempColor(temp: number): string {
  if (temp >= 100) return "var(--color-critico)";
  if (temp >= 90) return "var(--color-quente)";
  if (temp >= 80) return "var(--color-atencao)";
  return "var(--color-ink)";
}

function tempBarColor(temp: number): string {
  if (temp >= 100) return "var(--color-critico)";
  if (temp >= 90) return "var(--color-quente)";
  if (temp >= 80) return "var(--color-atencao)";
  return "rgba(242, 234, 219, 0.45)";
}

function SensorRow({ sensor }: { sensor: SensorReading }) {
  const color = tempColor(sensor.tempC);
  const fraction = Math.min(1, Math.max(0, (sensor.tempC - TEMP_MIN) / TEMP_SPAN));
  return (
    <div className="cv-row-sm grid h-[32px] grid-cols-[76px_84px_minmax(0,1fr)_auto_88px] items-center gap-2 border-b border-line text-[12.5px]">
      <span className="font-mono text-[10.5px] font-semibold tabular-nums" style={{ color }}>
        {tempC(sensor.tempC)}
      </span>
      <span className="h-[2px] w-full bg-track">
        <span
          className="meter-fill block h-full w-full"
          style={{ transform: `scaleX(${fraction})`, background: tempBarColor(sensor.tempC) }}
        />
      </span>
      <span className="truncate font-medium text-ink">{sensor.label ?? "Unnamed"}</span>
      {sensor.coreLabel ? (
        <span className="flex h-[16px] min-w-[18px] items-center justify-center bg-ink px-1 font-mono text-[8.5px] font-semibold text-bg">
          {sensor.coreLabel}
        </span>
      ) : (
        <span className="w-[18px]" />
      )}
      <span className="truncate text-right font-mono text-[9.5px] text-faint" title={sensor.key}>
        {sensor.key}
      </span>
    </div>
  );
}

export default function Sensors({ snapshot }: { snapshot: Snapshot }) {
  const [group, setGroup] = useState<SensorGroup | null>(null);
  const [query, setQuery] = useState("");

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return snapshot.sensors
      .filter((sensor) => !group || sensor.group === group)
      .filter(
        (sensor) =>
          !q ||
          sensor.key.toLowerCase().includes(q) ||
          (sensor.label ?? "").toLowerCase().includes(q) ||
          (sensor.coreLabel ?? "").toLowerCase().includes(q),
      )
      .sort((a, b) => b.tempC - a.tempC || a.key.localeCompare(b.key));
  }, [snapshot.sensors, group, query]);

  const byGroup = useMemo(() => {
    const map = new Map<SensorGroup, SensorReading[]>();
    for (const sensor of filtered) {
      const list = map.get(sensor.group) ?? [];
      list.push(sensor);
      map.set(sensor.group, list);
    }
    return map;
  }, [filtered]);

  const counts = useMemo(() => {
    const map = new Map<SensorGroup, number>();
    for (const sensor of snapshot.sensors) map.set(sensor.group, (map.get(sensor.group) ?? 0) + 1);
    return map;
  }, [snapshot.sensors]);

  return (
    <div>
      <div className="flex flex-wrap items-end gap-x-5 gap-y-1 border-b border-line">
        {([null, ...GROUPS] as (SensorGroup | null)[]).map((id) => {
          const active = group === id;
          const label = id === null ? "All" : SHORT_GROUP[id];
          const count = id === null ? snapshot.sensors.length : (counts.get(id) ?? 0);
          return (
            <button
              key={id ?? "all"}
              onClick={() => setGroup(id)}
              className={`-mb-px flex items-baseline gap-1.5 border-b-2 pb-2 text-[12.5px] ${
                active
                  ? "border-vermilion font-medium text-ink"
                  : "border-transparent text-muted hover:text-ink"
              }`}
            >
              <span>{label}</span>
              <span className="font-mono text-[10px] tabular-nums text-faint">{count}</span>
            </button>
          );
        })}
      </div>

      <div className="mt-3.5 flex items-center justify-between gap-4">
        <label className="flex w-64 items-center gap-2 border-b border-line pb-1.5 transition-colors focus-within:border-vermilion">
          <Icon name="search" className="h-3.5 w-3.5 shrink-0 text-faint" />
          <input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Name, SMC key or core"
            aria-label="Filter sensors"
            className="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-faint"
          />
        </label>
        <span className="font-mono text-[10px] tabular-nums text-faint">
          {filtered.length} of {snapshot.sensors.length} sensors
        </span>
      </div>

      {snapshot.sensors.length === 0 ? (
        <div className="mt-5 border-y border-line py-8 text-center">
          <div className="text-[14px] font-medium text-ink">No temperature sensors available</div>
          <p className="mx-auto mt-1.5 max-w-[46ch] text-[12px] text-muted">
            This Mac didn't expose SMC readings to the system.
          </p>
        </div>
      ) : filtered.length === 0 ? (
        <p className="mt-6 text-[12.5px] text-muted">No sensors match this filter.</p>
      ) : (
        GROUPS.map((id) => {
          const list = byGroup.get(id);
          if (!list || list.length === 0) return null;
          const temps = list.map((sensor) => sensor.tempC);
          const avg = temps.reduce((sum, v) => sum + v, 0) / temps.length;
          const max = Math.max(...temps);
          const hottest = list[0];
          return (
            <section key={id} className="mt-6">
              <div className="flex items-baseline justify-between gap-3 border-b border-line-strong pb-2">
                <h2 className="text-[14px] font-medium text-ink">{GROUP_LABEL[id]}</h2>
                <span className="truncate font-mono text-[10px] tabular-nums text-faint">
                  {list.length} {list.length === 1 ? "sensor" : "sensors"} · avg {tempNumber(avg)} °C · max{" "}
                  {tempNumber(max)} °C{list.length > 1 ? ` · ${hottest.key}` : ""}
                </span>
              </div>
              <div>
                {list.map((sensor) => (
                  <SensorRow key={sensor.key} sensor={sensor} />
                ))}
              </div>
            </section>
          );
        })
      )}
    </div>
  );
}
