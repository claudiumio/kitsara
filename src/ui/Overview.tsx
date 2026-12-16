import { memo, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";
import { motion, useReducedMotion, useSpring, type MotionStyle } from "motion/react";
import type { Snapshot, ThermalPressure } from "../types";
import type { BlockId, BlockLayout, BlockSize, OverviewSettings } from "../settings";
import {
  STATUS_ADVICE,
  STATUS_COLOR,
  STATUS_LABEL,
  frequency,
  memory,
  percent,
  tempC,
  tempNumber,
  tempOpt,
  watts,
} from "../types";
import { HeroIcon } from "./icons";

const GAUGE_MIN = 30;
const GAUGE_MAX = 110;
const CHART_Y_MIN = 30;
const CHART_Y_MAX = 112;

const PRESSURE_LABEL: Record<ThermalPressure, string> = {
  Nominal: "Nominal",
  Moderate: "Moderate",
  Heavy: "High",
  Trapping: "Critical",
  Sleeping: "Sleeping",
  Unknown: "Unavailable",
};

type StatusKey = keyof typeof STATUS_COLOR;

function statusOf(temp: number): StatusKey {
  if (temp >= 100) return "Critico";
  if (temp >= 90) return "Quente";
  if (temp >= 80) return "Atencao";
  return "Normal";
}

function tempInk(temp: number): string {
  const status = statusOf(temp);
  return status === "Normal" ? "var(--color-ink)" : STATUS_COLOR[status];
}

const GAUGE_TICKS: number[] = [];
for (let t = GAUGE_MIN; t <= GAUGE_MAX; t += 5) GAUGE_TICKS.push(t);

function gaugePct(temp: number): number {
  return Math.min(100, Math.max(0, ((temp - GAUGE_MIN) / (GAUGE_MAX - GAUGE_MIN)) * 100));
}

// Régua estática: memoizada para não reconciliar 20 nós a cada amostra.
const GaugeTicks = memo(function GaugeTicks() {
  return (
    <>
      {GAUGE_TICKS.map((t) => (
        <div
          key={t}
          className="absolute bottom-[15px] w-px bg-line-strong"
          style={{ left: `${gaugePct(t)}%`, height: t % 10 === 0 ? 9 : 5, opacity: t % 10 === 0 ? 1 : 0.45 }}
        />
      ))}
      <div className="absolute inset-x-0 bottom-[10px] h-[3px] bg-track" />
      {[40, 60, 80, 100].map((t) => (
        <span
          key={t}
          className="absolute bottom-0 -translate-x-1/2 font-mono text-[9.5px] tabular-nums text-faint"
          style={{ left: `${gaugePct(t)}%` }}
        >
          {t}
        </span>
      ))}
    </>
  );
});

// Mola sobre-amortecida: desliza até o novo valor sem passar do ponto.
const GAUGE_SPRING = { stiffness: 110, damping: 24, mass: 0.7 } as const;

function Gauge({ value }: { value: number }) {
  const reduceMotion = useReducedMotion();
  const trackRef = useRef<HTMLDivElement>(null);
  const [trackW, setTrackW] = useState(0);

  useLayoutEffect(() => {
    const el = trackRef.current;
    if (!el) return;
    const measure = () => setTrackW(el.getBoundingClientRect().width);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const pct = gaugePct(value);
  const color = STATUS_COLOR[statusOf(value)];
  const fillSpring = useSpring(0, GAUGE_SPRING);
  const markSpring = useSpring(0, GAUGE_SPRING);

  useEffect(() => {
    if (reduceMotion) return;
    fillSpring.set(pct / 100);
    markSpring.set((pct / 100) * trackW);
  }, [pct, trackW, reduceMotion, fillSpring, markSpring]);

  // A animação roda nos MotionValues (fora do ciclo de render do React), só com transform.
  const fillStyle: MotionStyle = reduceMotion
    ? { transform: `scaleX(${pct / 100})`, backgroundColor: color }
    : { scaleX: fillSpring, backgroundColor: color };
  const markerStyle: MotionStyle = reduceMotion
    ? { transform: `translateX(${(pct / 100) * trackW}px)` }
    : { x: markSpring };

  return (
    <div ref={trackRef} role="img" aria-label={`General temperature: ${tempC(value)}`} className="relative h-[34px] w-full">
      <GaugeTicks />
      <motion.div
        className="absolute inset-x-0 bottom-[10px] h-[3px] origin-left transition-colors duration-300 ease-out"
        style={fillStyle}
      />
      <motion.div className="pointer-events-none absolute inset-0" style={markerStyle}>
        <div
          className="absolute bottom-0 -left-[1px] h-[22px] w-[2px] transition-colors duration-300 ease-out"
          style={{ background: color }}
        >
          <div
            className="absolute -top-[4px] left-1/2 h-[7px] w-[7px] -translate-x-1/2 rotate-45 transition-colors duration-300 ease-out"
            style={{ background: color }}
          />
        </div>
      </motion.div>
    </div>
  );
}

function Chart({ history, hover, tick }: { history: number[]; hover: number | null; tick: number }) {
  const W = 600;
  const H = 170;
  const n = Math.max(history.length, 2);
  const x = (i: number) => (i / (n - 1)) * W;
  const y = (v: number) =>
    H - ((Math.min(Math.max(v, CHART_Y_MIN), CHART_Y_MAX) - CHART_Y_MIN) / (CHART_Y_MAX - CHART_Y_MIN)) * H;
  const points = history.length >= 2 ? history.map((v, i) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`) : [];
  const area = points.length ? `0,${H} ${points.join(" ")} ${x(history.length - 1).toFixed(1)},${H}` : "";
  const lastX = history.length >= 2 ? x(history.length - 1) : 0;
  const last = history[history.length - 1];
  const lastY = last !== undefined ? y(last) : y(CHART_Y_MIN);
  const dotColor = last === undefined ? "var(--color-ink)" : STATUS_COLOR[statusOf(last)];
  // O traço muda de cor conforme a faixa térmica: verde abaixo de 80, âmbar, laranja e vermelho acima.
  const lineStops = [
    { offset: 0, color: "var(--color-critico)" },
    { offset: y(100) / H, color: "var(--color-critico)" },
    { offset: y(90) / H, color: "var(--color-quente)" },
    { offset: y(80) / H, color: "var(--color-atencao)" },
    { offset: y(79.9) / H, color: "var(--color-normal)" },
    { offset: 1, color: "var(--color-normal)" },
  ];

  return (
    <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" className="block h-full w-full">
      <defs>
        <linearGradient id="ov-line" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2={H}>
          {lineStops.map((stop, i) => (
            <stop key={i} offset={stop.offset} stopColor={stop.color} />
          ))}
        </linearGradient>
      </defs>
      {Array.from({ length: 5 }, (_, i) => (
        <line
          key={`v${i}`}
          x1={((i + 1) * W) / 6}
          x2={((i + 1) * W) / 6}
          y1={0}
          y2={H}
          stroke="var(--color-ink)"
          strokeOpacity={0.05}
          strokeWidth={1}
          vectorEffect="non-scaling-stroke"
        />
      ))}
      {[80, 90, 100].map((t) => (
        <line
          key={`t${t}`}
          x1={0}
          x2={W}
          y1={y(t)}
          y2={y(t)}
          stroke="var(--color-ink)"
          strokeOpacity={0.2}
          strokeWidth={1}
          strokeDasharray="2 5"
          vectorEffect="non-scaling-stroke"
        />
      ))}
      {area && <polygon className="chart-area" points={area} fill="url(#ov-line)" fillOpacity={0.12} />}
      {points.length > 0 && (
        <polyline
          className="chart-draw"
          pathLength={1}
          points={points.join(" ")}
          fill="none"
          stroke="url(#ov-line)"
          strokeWidth={1.75}
          strokeLinejoin="round"
          strokeLinecap="round"
          vectorEffect="non-scaling-stroke"
        />
      )}
      {last !== undefined && history.length >= 2 && (
        <circle
          key={`ping-${tick}`}
          className="chart-ping"
          cx={lastX}
          cy={lastY}
          r={3.5}
          fill="none"
          stroke={dotColor}
          strokeWidth={1.5}
          vectorEffect="non-scaling-stroke"
        />
      )}
      {last !== undefined && (
        <circle
          cx={lastX}
          cy={lastY}
          r={3.5}
          fill={dotColor}
          stroke="var(--color-panel)"
          strokeWidth={2}
          vectorEffect="non-scaling-stroke"
        />
      )}
      {hover !== null && hover < history.length && history.length >= 2 && (
        <>
          <line
            x1={x(hover)}
            x2={x(hover)}
            y1={0}
            y2={H}
            stroke="var(--color-ink)"
            strokeOpacity={0.3}
            strokeWidth={1}
            vectorEffect="non-scaling-stroke"
          />
          <circle
            cx={x(hover)}
            cy={y(history[hover])}
            r={3.5}
            fill="var(--color-ink)"
            stroke="var(--color-panel)"
            strokeWidth={1.5}
            vectorEffect="non-scaling-stroke"
          />
        </>
      )}
    </svg>
  );
}

function HistoryPanel({ history, tick, height }: { history: number[]; tick: number; height: number }) {
  const [hover, setHover] = useState<number | null>(null);
  const stats = useMemo(() => {
    if (history.length === 0) return null;
    let min = Infinity;
    let max = -Infinity;
    let sum = 0;
    for (const v of history) {
      if (v < min) min = v;
      if (v > max) max = v;
      sum += v;
    }
    return { min, max, avg: sum / history.length };
  }, [history]);

  return (
    <div className="flex min-w-0 flex-col">
      <div className="flex items-center justify-between gap-3">
        <h2 className="flex items-center gap-2 text-[13.5px] font-medium text-ink">
          <HeroIcon name="chart" className="h-[15px] w-[15px] shrink-0 text-faint" />
          Last 3 minutes
        </h2>
        <span className="font-mono text-[10px] tabular-nums text-faint">{history.length} {history.length === 1 ? "sample" : "samples"}</span>
      </div>

      <div className="relative mt-3 border border-line bg-panel" style={{ height }}>
        <div
          className="relative h-full w-full"
          onPointerMove={(event) => {
            if (history.length < 2) return;
            const rect = event.currentTarget.getBoundingClientRect();
            const ratio = Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width));
            setHover(Math.round(ratio * (history.length - 1)));
          }}
          onPointerLeave={() => setHover(null)}
        >
          <div className="absolute inset-0">
            <Chart history={history} hover={hover} tick={tick} />
          </div>
        </div>
        {hover !== null && history[hover] !== undefined && history.length >= 2 && (
          <div
            className="pointer-events-none absolute top-1.5 z-10 -translate-x-1/2 border border-line-strong bg-panel px-1.5 py-[3px] font-mono text-[10px] tabular-nums text-ink"
            style={{
              left: `${Math.min(93, Math.max(7, (hover / Math.max(history.length - 1, 1)) * 100))}%`,
            }}
          >
            {tempC(history[hover])}
          </div>
        )}
        {history.length < 2 && (
          <div className="pointer-events-none absolute inset-0 flex items-center justify-center font-mono text-[10px] text-faint">
            collecting samples…
          </div>
        )}
      </div>

      <div className="mt-2.5 flex items-center justify-between border-t border-line pt-2 text-[11px] text-faint">
        <span>
          Min <span className="ml-1 font-mono tabular-nums text-muted">{stats ? tempNumber(stats.min) : "—"}</span>
        </span>
        <span>
          Avg <span className="ml-1 font-mono tabular-nums text-muted">{stats ? tempNumber(stats.avg) : "—"}</span>
        </span>
        <span>
          Max <span className="ml-1 font-mono tabular-nums text-muted">{stats ? tempNumber(stats.max) : "—"}</span>
        </span>
      </div>
    </div>
  );
}

function usageDetail(hasMetrics: boolean, usage: number | null | undefined, freqMhz?: number | null): string {
  if (!hasMetrics) return "no usage reading";
  const parts: string[] = [];
  if (usage !== null && usage !== undefined) parts.push(`use ${percent(usage * 100)}`);
  if (freqMhz !== null && freqMhz !== undefined && freqMhz > 0) parts.push(frequency(freqMhz));
  return parts.length > 0 ? parts.join(" · ") : "no usage reading";
}

const METRIC_VALUE_PX: Record<BlockSize, number> = { sm: 21, md: 26, lg: 33 };

function Metric({
  label,
  value,
  detail,
  color,
  size = "md",
}: {
  label: string;
  value: string;
  detail: string;
  color?: string;
  size?: BlockSize;
}) {
  return (
    <div className="min-w-0 px-5 py-4 first:pl-0 last:pr-0">
      <div className="text-[11.5px] text-muted">{label}</div>
      <div
        className="mt-1.5 whitespace-nowrap font-semibold leading-none tracking-[-0.02em] tabular-nums"
        style={{ color: color ?? "var(--color-ink)", fontSize: METRIC_VALUE_PX[size] }}
      >
        {value}
      </div>
      <div className="mt-2 truncate text-[11px] text-muted">{detail}</div>
    </div>
  );
}

function TopProcesses({
  snapshot,
  onShowProcesses,
  limit,
}: {
  snapshot: Snapshot;
  onShowProcesses: () => void;
  limit: number;
}) {
  const top = useMemo(() => [...snapshot.processes].sort((a, b) => b.cpuPct - a.cpuPct).slice(0, limit), [snapshot.processes, limit]);
  const scaleMax = Math.max(top[0]?.cpuPct ?? 0, 10);

  return (
    <section>
      <div className="flex items-end justify-between gap-4 border-b border-line-strong pb-2.5">
        <div className="min-w-0">
          <h2 className="flex items-center gap-2 text-[14px] font-medium text-ink">
            <HeroIcon name="fire" className="h-[15px] w-[15px] shrink-0 text-vermilion" />
            Who's using the most CPU
          </h2>
          <p className="mt-1 text-[11.5px] text-muted">
            {limit} {limit === 1 ? "process" : "processes"} with the most CPU right now.
          </p>
        </div>
        <button
          onClick={onShowProcesses}
          className="group/link inline-flex shrink-0 items-center gap-1 text-[12px] font-medium text-vermilion hover:text-ink"
        >
          See all
          <HeroIcon
            name="arrowRight"
            className="h-3.5 w-3.5 transition-transform duration-200 ease-[cubic-bezier(0.23,1,0.32,1)] group-hover/link:translate-x-0.5"
          />
        </button>
      </div>
      {top.length === 0 ? (
        <p className="pt-3 text-[12px] text-muted">No process readings right now.</p>
      ) : (
        <div>
          {top.map((proc, i) => (
            <div
              key={proc.pid}
              className="grid h-[36px] grid-cols-[24px_minmax(0,1fr)_150px_64px] items-center gap-2 border-b border-line text-[12.5px]"
            >
              <span className="font-mono text-[10px] tabular-nums text-faint">{String(i + 1).padStart(2, "0")}</span>
              <span className="truncate font-medium text-ink">
                {proc.name}
                <span className="ml-2 font-mono text-[10px] font-normal text-faint">{proc.pid}</span>
              </span>
              <span className="flex items-center gap-2">
                <span className="h-[2px] flex-1 bg-track">
                  <span
                    className="meter-fill block h-full w-full"
                    style={{
                      transform: `scaleX(${Math.min(1, proc.cpuPct / scaleMax)})`,
                      background: proc.cpuPct >= 10 ? "var(--color-vermilion)" : "rgba(242, 234, 219, 0.5)",
                    }}
                  />
                </span>
                <span className="w-[44px] text-right font-mono text-[10.5px] tabular-nums text-ink">
                  {percent(proc.cpuPct)}
                </span>
              </span>
              <span className="text-right font-mono text-[10px] tabular-nums text-faint">
                {memory(proc.memoryBytes)}
              </span>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

const HERO_PX: Record<BlockSize, number> = { sm: 84, md: 120, lg: 150 };
const UNIT_PX: Record<BlockSize, number> = { sm: 18, md: 24, lg: 30 };
const CHART_PX: Record<BlockSize, number> = { sm: 118, md: 156, lg: 214 };
const PROCESS_ROWS: Record<BlockSize, number> = { sm: 3, md: 5, lg: 8 };
const SIZE_ORDER: BlockSize[] = ["sm", "md", "lg"];
const SIZE_SHORT: Record<BlockSize, string> = { sm: "S", md: "M", lg: "L" };
const BLOCK_LABEL: Record<BlockId, string> = {
  hero: "Temperature",
  chart: "History chart",
  metrics: "Key metrics",
  processes: "Top processes",
};
const HALF_WIDTH = "calc(50% - 20px)";

function LayoutButton({
  label,
  onClick,
  disabled = false,
  children,
}: {
  label: string;
  onClick: () => void;
  disabled?: boolean;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={onClick}
      className="flex h-6 min-w-6 items-center justify-center px-1 text-[10.5px] font-medium text-muted transition-colors duration-150 hover:bg-white/[0.05] hover:text-ink disabled:cursor-not-allowed disabled:opacity-30 disabled:hover:bg-transparent"
    >
      {children}
    </button>
  );
}

export default function Overview({
  snapshot,
  history,
  onShowProcesses,
  overview,
  onOverviewChange,
}: {
  snapshot: Snapshot;
  history: number[];
  onShowProcesses: () => void;
  overview: OverviewSettings;
  onOverviewChange: (next: OverviewSettings) => void;
}) {
  const temp = snapshot.generalC;
  const status: StatusKey = temp === null ? "Normal" : statusOf(temp);
  const color = STATUS_COLOR[status];
  const power = snapshot.power;
  const hasMetrics = power.memTotal !== 0;
  const blocks = overview.blocks;
  const customize = overview.customize;

  const hottestCore = snapshot.cores
    .filter((core) => core.tempC !== null)
    .sort((a, b) => (b.tempC as number) - (a.tempC as number))[0];

  const memPct = power.memTotal > 0 ? (power.memUsed / power.memTotal) * 100 : 0;
  const energyDetail = `chip ${watts(power.chipW)}${power.batteryPercent !== null ? ` · battery ${power.batteryPercent}%` : ""}`;
  const pressureLabel = PRESSURE_LABEL[snapshot.pressure] ?? "—";

  function patchBlock(id: BlockId, patch: Partial<BlockLayout>) {
    onOverviewChange({ ...overview, blocks: blocks.map((b) => (b.id === id ? { ...b, ...patch } : b)) });
  }

  function moveBlock(index: number, direction: -1 | 1) {
    const target = index + direction;
    if (target < 0 || target >= blocks.length) return;
    const next = blocks.slice();
    [next[index], next[target]] = [next[target], next[index]];
    onOverviewChange({ ...overview, blocks: next });
  }

  function cycleSize(block: BlockLayout) {
    const next = SIZE_ORDER[(SIZE_ORDER.indexOf(block.size) + 1) % SIZE_ORDER.length];
    patchBlock(block.id, { size: next });
  }

  function renderBlock(block: BlockLayout) {
    if (block.id === "hero") {
      const heroPx = block.width === "half" ? Math.min(HERO_PX[block.size], 118) : HERO_PX[block.size];
      return (
        <div className="flex min-w-0 flex-col">
          <div className="flex items-center justify-between gap-3">
            <span className="text-[12px] text-muted">General temperature</span>
            <span className="flex items-center gap-1.5 text-[12px] font-medium" style={{ color }}>
              <span className="h-[6px] w-[6px] shrink-0" style={{ background: color }} />
              {STATUS_LABEL[status]}
            </span>
          </div>
          <div className="mt-1.5 flex items-start">
            <span
              className="font-serif leading-[0.82] tracking-[-0.05em] tabular-nums text-ink"
              style={{ fontSize: heroPx }}
            >
              {temp === null ? "—" : tempNumber(temp)}
            </span>
            <span className="mt-1.5 ml-2.5 font-serif text-muted" style={{ fontSize: UNIT_PX[block.size] }}>
              °C
            </span>
          </div>
          <p className="mt-3 max-w-[44ch] text-[13px] leading-relaxed text-muted">{STATUS_ADVICE[status]}</p>

          <div className="mt-6">
            <Gauge value={temp ?? GAUGE_MIN} />
            <div className="mt-2 flex flex-wrap items-center gap-x-5 gap-y-1 text-[11px] text-faint">
              <span>
                Hottest core{" "}
                <span
                  className="font-mono tabular-nums"
                  style={{
                    color:
                      hottestCore && hottestCore.tempC !== null ? tempInk(hottestCore.tempC) : "var(--color-faint)",
                  }}
                >
                  {hottestCore && hottestCore.tempC !== null
                    ? `${hottestCore.label} ${tempC(hottestCore.tempC)}`
                    : "—"}
                </span>
              </span>
              <span>
                macOS pressure <span className="text-muted">{pressureLabel}</span>
              </span>
            </div>
          </div>
        </div>
      );
    }

    if (block.id === "chart") {
      return <HistoryPanel history={history} tick={snapshot.seq} height={CHART_PX[block.size]} />;
    }

    if (block.id === "metrics") {
      return (
        <section className="grid grid-cols-4 divide-x divide-line border-y border-line">
          <Metric
            label="Processor"
            value={tempOpt(snapshot.cpuC)}
            detail={usageDetail(hasMetrics, power.cpuUsage, power.cpuFreqMhz)}
            color={snapshot.cpuC === null ? undefined : tempInk(snapshot.cpuC)}
            size={block.size}
          />
          <Metric
            label="GPU"
            value={tempOpt(snapshot.gpuC)}
            detail={usageDetail(hasMetrics, power.gpuUsage, power.gpuFreqMhz)}
            color={snapshot.gpuC === null ? undefined : tempInk(snapshot.gpuC)}
            size={block.size}
          />
          <Metric
            label="Memory"
            value={power.memTotal > 0 ? memory(power.memUsed) : "—"}
            detail={power.memTotal > 0 ? `${percent(memPct)} of ${memory(power.memTotal)}` : "no reading"}
            size={block.size}
          />
          <Metric
            label="Energy"
            value={hasMetrics ? watts(power.sysW) : "—"}
            detail={hasMetrics ? energyDetail : "no reading"}
            size={block.size}
          />
        </section>
      );
    }

    return <TopProcesses snapshot={snapshot} onShowProcesses={onShowProcesses} limit={PROCESS_ROWS[block.size]} />;
  }

  const anyVisible = blocks.some((block) => block.visible);

  return (
    <div className="flex flex-wrap items-start gap-x-10 gap-y-8">
      {!anyVisible && !customize && (
        <div className="w-full border-y border-line py-8 text-center">
          <p className="text-[13px] text-muted">All Overview blocks are hidden.</p>
          <p className="mt-1 text-[11.5px] text-faint">Turn them back on in Settings → Overview.</p>
        </div>
      )}
      {blocks.map((block, index) => {
        const width = block.width === "half" ? HALF_WIDTH : "100%";
        if (!block.visible) {
          if (!customize) return null;
          return (
            <div
              key={block.id}
              style={{ width }}
              className="flex min-h-[92px] flex-col items-center justify-center gap-2 border border-dashed border-line-strong/60 py-6 text-[11.5px] text-faint"
            >
              <span>{BLOCK_LABEL[block.id]} is hidden</span>
              <button
                type="button"
                onClick={() => patchBlock(block.id, { visible: true })}
                className="pressable inline-flex h-7 items-center gap-1.5 border border-line-strong px-2.5 text-[11.5px] text-muted hover:border-ink hover:text-ink"
              >
                <HeroIcon name="eye" className="h-3.5 w-3.5" />
                Show
              </button>
            </div>
          );
        }

        return (
          <div
            key={block.id}
            style={{ width }}
            className={`relative min-w-0 ${
              customize ? "border border-dashed border-line-strong/70 px-3.5 pb-3.5 pt-9" : ""
            }`}
          >
            {customize && (
              <div className="absolute -top-3 right-2 z-20 flex items-center gap-0.5 border border-line-strong bg-panel px-1 py-0.5 shadow-[0_8px_24px_rgba(0,0,0,0.5)]">
                <LayoutButton label={`Move ${BLOCK_LABEL[block.id]} up`} disabled={index === 0} onClick={() => moveBlock(index, -1)}>
                  <HeroIcon name="arrowUp" className="h-3.5 w-3.5" />
                </LayoutButton>
                <LayoutButton
                  label={`Move ${BLOCK_LABEL[block.id]} down`}
                  disabled={index === blocks.length - 1}
                  onClick={() => moveBlock(index, 1)}
                >
                  <HeroIcon name="arrowDown" className="h-3.5 w-3.5" />
                </LayoutButton>
                {(block.id === "hero" || block.id === "chart") && (
                  <LayoutButton
                    label={`${block.width === "half" ? "Make" : "Make"} ${BLOCK_LABEL[block.id]} ${block.width === "half" ? "full width" : "half width"}`}
                    onClick={() => patchBlock(block.id, { width: block.width === "half" ? "full" : "half" })}
                  >
                    <span className="px-0.5 font-mono">{block.width === "half" ? "Half" : "Full"}</span>
                  </LayoutButton>
                )}
                <LayoutButton label={`Resize ${BLOCK_LABEL[block.id]}`} onClick={() => cycleSize(block)}>
                  <span className="px-0.5 font-mono">{SIZE_SHORT[block.size]}</span>
                </LayoutButton>
                <LayoutButton label={`Hide ${BLOCK_LABEL[block.id]}`} onClick={() => patchBlock(block.id, { visible: false })}>
                  <HeroIcon name="eyeSlash" className="h-3.5 w-3.5" />
                </LayoutButton>
              </div>
            )}
            {renderBlock(block)}
          </div>
        );
      })}
    </div>
  );
}

export function LiteOverview({ temp, onActivate }: { temp: number | null; onActivate: () => void }) {
  const status: StatusKey = temp === null ? "Normal" : statusOf(temp);
  const color = STATUS_COLOR[status];

  return (
    <div className="mx-auto flex w-full max-w-[560px] flex-col items-center pt-2 text-center">
      <span className="text-[12px] text-muted">General temperature</span>
      <div className="mt-2 flex items-start justify-center">
        <span className="font-serif text-[132px] leading-[0.82] tracking-[-0.05em] tabular-nums text-ink">
          {temp === null ? "—" : tempNumber(temp)}
        </span>
        <span className="mt-3 ml-2.5 font-serif text-[26px] text-muted">°C</span>
      </div>
      <div className="mt-4 flex items-center gap-2 text-[13px] font-medium" style={{ color }}>
        <span className="h-[6px] w-[6px] shrink-0" style={{ background: color }} />
        {STATUS_LABEL[status]}
      </div>
      <p className="mt-2.5 max-w-[40ch] text-[13px] leading-relaxed text-muted">{STATUS_ADVICE[status]}</p>

      <div className="mt-8 w-full">
        <Gauge value={temp ?? GAUGE_MIN} />
      </div>

      <div className="mt-10 w-full border-t border-line pt-5 text-left">
        <div className="flex items-center justify-between gap-6">
          <div className="min-w-0">
            <h2 className="text-[13.5px] font-medium text-ink">Unlock the full picture</h2>
            <p className="mt-1.5 max-w-[46ch] text-[12px] leading-relaxed text-muted">
              Without a license Kitsara shows the general temperature only. With one you also get per-core
              temperatures, the processes using the most CPU, every SMC sensor and power draw.
            </p>
          </div>
          <button
            onClick={onActivate}
            className="pressable inline-flex h-9 shrink-0 items-center gap-1.5 bg-vermilion px-4 text-[12.5px] font-semibold text-[#170b08] hover:bg-vermilion-deep hover:text-ink"
          >
            <HeroIcon name="key" className="h-3.5 w-3.5" />
            Activate license
          </button>
        </div>
      </div>
    </div>
  );
}