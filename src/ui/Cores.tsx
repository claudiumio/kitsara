import type { CoreKind, CoreReading, Snapshot } from "../types";
import { frequency, percent, tempNumber } from "../types";

const KIND_LABEL: Record<CoreKind, string> = {
  Performance: "performance",
  Efficiency: "efficiency",
  Super: "super",
  Unknown: "unknown",
};

function kindLetter(kind: CoreKind): string {
  if (kind === "Performance") return "P";
  if (kind === "Efficiency") return "E";
  if (kind === "Super") return "S";
  return "?";
}

function tempInk(temp: number): string {
  if (temp >= 100) return "var(--color-critico)";
  if (temp >= 90) return "var(--color-quente)";
  if (temp >= 80) return "var(--color-atencao)";
  return "var(--color-ink)";
}

function KindTag({ kind }: { kind: CoreKind }) {
  const tone =
    kind === "Performance"
      ? "bg-ink text-bg"
      : kind === "Super"
        ? "border border-vermilion/60 text-vermilion"
        : kind === "Efficiency"
          ? "border border-line-strong text-muted"
          : "border border-line text-faint";
  return (
    <span className={`flex h-[18px] w-[18px] shrink-0 items-center justify-center font-mono text-[9px] font-semibold ${tone}`}>
      {kindLetter(kind)}
    </span>
  );
}

function Sparkline({ values }: { values: number[] }) {
  if (values.length < 2) return <div className="h-[32px] w-full" />;
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = max - min || 1;
  const points = values
    .map((v, i) => `${((i / (values.length - 1)) * 100).toFixed(1)},${(30 - ((v - min) / span) * 28).toFixed(1)}`)
    .join(" ");
  return (
    <svg viewBox="0 0 100 32" preserveAspectRatio="none" className="block h-[32px] w-full" aria-hidden="true">
      <polyline
        className="chart-draw"
        pathLength={1}
        points={points}
        fill="none"
        stroke="var(--color-ink)"
        strokeOpacity={0.5}
        strokeWidth={1.3}
        strokeLinejoin="round"
        vectorEffect="non-scaling-stroke"
      />
    </svg>
  );
}

function CoreCell({ core, values }: { core: CoreReading; values: number[] }) {
  const detailParts: string[] = [];
  if (core.usage !== null) detailParts.push(`use ${percent(core.usage * 100)}`);
  if (core.freqMhz !== null && core.freqMhz > 0) detailParts.push(frequency(core.freqMhz));
  const detail = detailParts.length > 0 ? detailParts.join(" · ") : "no usage reading";

  return (
    <div className="border-r border-b border-line bg-panel/40 p-4">
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2.5">
          <KindTag kind={core.kind} />
          <div>
            <div className="text-[13.5px] font-semibold leading-none text-ink">{core.label}</div>
            <div className="mt-1.5 text-[11px] leading-none text-muted">{KIND_LABEL[core.kind]}</div>
          </div>
        </div>
        <div
          className="whitespace-nowrap text-[21px] font-semibold leading-none tracking-[-0.01em] tabular-nums"
          style={{ color: core.tempC === null ? "var(--color-faint)" : tempInk(core.tempC) }}
        >
          {core.tempC === null ? "—" : tempNumber(core.tempC)}
          <span className="ml-0.5 text-[11px] font-normal text-faint">°C</span>
        </div>
      </div>

      <div className="mt-3.5">
        <Sparkline values={values} />
      </div>

      <div className="mt-2.5 h-[2px] w-full bg-track">
        <div
          className="meter-fill block h-full w-full"
          style={{
            transform: `scaleX(${Math.min(Math.max(core.usage ?? 0, 0), 1)})`,
            background: (core.usage ?? 0) >= 0.8 ? "var(--color-vermilion)" : "rgba(242, 234, 219, 0.5)",
          }}
        />
      </div>
      <div className="mt-2 font-mono text-[10px] text-faint">{detail}</div>
    </div>
  );
}

export default function Cores({
  snapshot,
  coreHistory,
}: {
  snapshot: Snapshot;
  coreHistory: Record<string, number[]>;
}) {
  const gaps = snapshot.chip.coreGaps ?? [];

  return (
    <div>
      <p className="max-w-[68ch] text-[12px] leading-relaxed text-muted">
        Performance cores handle the heavy work; efficiency cores handle everyday tasks. Not every chip has
        a sensor per core, so each reading may represent a group of cores.
      </p>

      {gaps.length > 0 && (
        <div className="mt-4 space-y-1.5">
          {gaps.map((gap) => (
            <div
              key={gap.kind}
              className="flex items-start gap-2.5 border border-atencao/40 bg-atencao/[0.07] px-3 py-2 text-[12px] leading-snug text-atencao"
            >
              <span className="mt-[6px] h-[5px] w-[5px] shrink-0 bg-atencao" />
              <span>
                This chip has {gap.cores} {KIND_LABEL[gap.kind]} {gap.cores === 1 ? "core" : "cores"} with no
                dedicated sensor ({gap.mapped} of {gap.cores} mapped). The value shown is an estimate.
              </span>
            </div>
          ))}
        </div>
      )}

      {snapshot.cores.length === 0 ? (
        <div className="mt-5 border-y border-line py-8 text-center">
          <div className="text-[14px] font-medium text-ink">Per-core temperature unavailable</div>
          <p className="mx-auto mt-1.5 max-w-[48ch] text-[12px] text-muted">
            This chip doesn't expose per-core temperature sensors to the system. Overview and Sensors still
            show the available readings.
          </p>
        </div>
      ) : (
        <>
          <div className="mt-5 grid grid-cols-2 border-t border-l border-line md:grid-cols-4">
            {snapshot.cores.map((core) => (
              <CoreCell
                key={core.label}
                core={core}
                values={coreHistory[core.label] ?? (core.tempC !== null ? [core.tempC] : [])}
              />
            ))}
          </div>
          <div className="mt-3.5 flex flex-wrap items-center justify-between gap-3 text-[11px] text-faint">
            <span>P performance · E efficiency · S super</span>
            <span>Alert bands at 80 · 90 · 100 °C</span>
          </div>
        </>
      )}
    </div>
  );
}
