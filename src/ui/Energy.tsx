import type { PowerReading, Snapshot } from "../types";
import { frequency, memory, percent, watts } from "../types";
import type { HeroIconName } from "./icons";
import { HeroIcon } from "./icons";

function BlockHeading({ label, note, icon }: { label: string; note?: string; icon: HeroIconName }) {
  return (
    <div className="flex items-baseline justify-between gap-3 border-b border-line-strong pb-2">
      <h2 className="flex items-center gap-2 text-[14px] font-medium text-ink">
        <HeroIcon name={icon} className="h-[15px] w-[15px] shrink-0 text-faint" />
        {label}
      </h2>
      {note && <span className="font-mono text-[10px] text-faint">{note}</span>}
    </div>
  );
}

function MeterRow({
  label,
  value,
  fraction,
  strong,
}: {
  label: string;
  value: string;
  fraction: number | null;
  strong?: boolean;
}) {
  return (
    <div className="flex h-[32px] items-center gap-3 border-b border-line last:border-b-0">
      <span className="min-w-0 flex-1 truncate text-[12.5px] font-medium text-ink">{label}</span>
      {fraction !== null && (
        <div className="h-[2px] w-[72px] shrink-0 bg-track">
          <div
            className="meter-fill block h-full w-full"
            style={{
              transform: `scaleX(${Math.min(Math.max(fraction, 0), 1)})`,
              background: strong ? "var(--color-vermilion)" : "rgba(242, 234, 219, 0.55)",
            }}
          />
        </div>
      )}
      <span className="shrink-0 whitespace-nowrap text-right font-mono text-[10.5px] tabular-nums text-ink">
        {value}
      </span>
    </div>
  );
}

function InfoRow({ label, value, color }: { label: string; value: string; color?: string }) {
  return (
    <div className="flex h-[32px] items-center justify-between gap-3 border-b border-line last:border-b-0">
      <span className="truncate text-[12.5px] font-medium text-ink">{label}</span>
      <span
        className="whitespace-nowrap font-mono text-[10.5px] tabular-nums"
        style={{ color: color ?? "var(--color-ink)" }}
      >
        {value}
      </span>
    </div>
  );
}

function powerBlock(power: PowerReading) {
  const rows = [
    { label: "Processor (CPU)", value: power.cpuW },
    { label: "GPU", value: power.gpuW },
    { label: "Neural Engine", value: power.aneW },
    { label: "Memory (RAM)", value: power.ramW },
    { label: "Whole chip", value: power.chipW },
    { label: "Whole system", value: power.sysW },
  ];
  const scale = Math.max(power.sysW, ...rows.map((r) => r.value), 1);
  return (
    <section>
      <BlockHeading label="Power now" note="read from the chip, no sudo" icon="energy" />
      {power.memTotal === 0 ? (
        <p className="mt-3 text-[12px] text-muted">
          Power and frequency readings aren't available on this Mac.
        </p>
      ) : (
        <>
          <div className="mt-4 flex items-baseline gap-2">
            <span className="font-serif text-[58px] leading-[0.85] tracking-[-0.03em] tabular-nums text-ink">
              {watts(power.sysW).replace(" W", "")}
            </span>
            <span className="font-serif text-[22px] text-muted">W</span>
            <span className="ml-2 text-[12px] text-muted">whole system</span>
          </div>
          <div className="mt-4">
            {rows.map((row) => (
              <MeterRow
                key={row.label}
                label={row.label}
                value={watts(row.value)}
                fraction={row.value / scale}
                strong={row.label === "Whole system"}
              />
            ))}
            {power.displayW !== null && (
              <MeterRow label="Display" value={watts(power.displayW)} fraction={power.displayW / scale} />
            )}
            {power.dcInW !== null && (
              <MeterRow label="Power input" value={watts(power.dcInW)} fraction={power.dcInW / scale} />
            )}
          </div>
          <p className="mt-3 max-w-[58ch] text-[11.5px] leading-relaxed text-muted">
            The whole chip adds up CPU, GPU, Neural Engine and memory. The whole system includes the
            display, ports and other components. Low values at idle are normal.
          </p>
        </>
      )}
    </section>
  );
}

function batteryBlock(power: PowerReading) {
  const usedFraction = power.memTotal > 0 ? power.memUsed / power.memTotal : null;
  const plugged = power.batteryPlugged;
  const statusText =
    plugged === true
      ? power.batteryCharging
        ? "Plugged in · charging"
        : "Plugged in · charged"
      : plugged === false
        ? "On battery"
        : power.batteryCharging
          ? "Charging"
          : "Battery";
  const pressurePct = power.memPressurePct;
  const pressureLabel =
    pressurePct === null ? "unavailable" : pressurePct <= 35 ? "Low" : pressurePct <= 70 ? "Moderate" : "High";
  const pressureColor =
    pressurePct !== null && pressurePct > 70
      ? "var(--color-critico)"
      : pressurePct !== null && pressurePct > 35
        ? "var(--color-atencao)"
        : "var(--color-normal)";

  return (
    <section>
      <BlockHeading label="Battery and memory" icon="battery" />
      {power.batteryPercent !== null ? (
        <div className="mt-3">
          <div className="flex items-baseline justify-between gap-3">
            <span className="font-serif text-[44px] leading-[0.85] tracking-[-0.02em] tabular-nums text-ink">
              {power.batteryPercent}
              <span className="text-[20px] text-muted">%</span>
            </span>
            <span className="font-mono text-[9.5px] uppercase tracking-[0.1em] text-muted">{statusText}</span>
          </div>
          <div className="mt-2 h-[3px] w-full bg-track">
            <div
              className="meter-fill block h-full w-full"
              style={{
                transform: `scaleX(${Math.min(Math.max(power.batteryPercent, 0), 100) / 100})`,
                background: power.batteryPercent <= 20 ? "var(--color-atencao)" : "rgba(242, 234, 219, 0.75)",
              }}
            />
          </div>
        </div>
      ) : (
        <p className="mt-3 text-[12px] text-muted">No battery on this Mac.</p>
      )}
      <div className="mt-4">
        {power.memTotal > 0 && usedFraction !== null && (
          <MeterRow
            label="Memory in use"
            value={`${memory(power.memUsed)} / ${memory(power.memTotal)}`}
            fraction={usedFraction}
            strong={usedFraction >= 0.85}
          />
        )}
        {power.memTotal > 0 ? (
          <>
            <InfoRow
              label="Memory pressure"
              value={`${pressureLabel} · ${percent(pressurePct ?? 0)}`}
              color={pressureColor}
            />
            <InfoRow label="Swap in use" value={memory(power.swapUsed)} />
          </>
        ) : (
          <p className="mt-2 text-[12px] text-muted">No memory readings on this machine.</p>
        )}
      </div>
    </section>
  );
}

function clocksBlock(snapshot: Snapshot) {
  const power = snapshot.power;
  const freq = (mhz: number | null) => (mhz !== null && mhz > 0 ? frequency(mhz) : "—");
  return (
    <section>
      <BlockHeading label="Clocks and fans" icon="clock" />
      <div className="mt-2">
        {power.memTotal === 0 ? (
          <p className="text-[12px] text-muted">Clocks unavailable on this Mac.</p>
        ) : (
          <>
            {power.perfFreqMhz !== null && <InfoRow label="Performance cores" value={freq(power.perfFreqMhz)} />}
            {power.effFreqMhz !== null && <InfoRow label="Efficiency cores" value={freq(power.effFreqMhz)} />}
            {power.superFreqMhz !== null && <InfoRow label="Super cores" value={freq(power.superFreqMhz)} />}
            {power.gpuFreqMhz > 0 && <InfoRow label="GPU" value={frequency(power.gpuFreqMhz)} />}
            {power.cpuFreqMhz > 0 && <InfoRow label="Fastest core" value={frequency(power.cpuFreqMhz)} />}
          </>
        )}
        {power.fans.length === 0 ? (
          <p className="mt-3 max-w-[58ch] text-[11.5px] leading-relaxed text-muted">
            This Mac has no fans: it cools passively through its aluminium body.
          </p>
        ) : (
          power.fans.map((fan) => (
            <MeterRow
              key={fan.name}
              label={fan.name}
              value={fan.maxRpm !== null && fan.maxRpm > 0 ? `${fan.rpm} of ${fan.maxRpm} rpm` : `${fan.rpm} rpm`}
              fraction={fan.maxRpm !== null && fan.maxRpm > 0 ? fan.rpm / fan.maxRpm : null}
            />
          ))
        )}
      </div>
    </section>
  );
}

export default function Energy({ snapshot }: { snapshot: Snapshot }) {
  return (
    <div className="grid grid-cols-[minmax(0,1.12fr)_minmax(0,0.88fr)] gap-x-10">
      {powerBlock(snapshot.power)}
      <div className="flex flex-col gap-8">
        {batteryBlock(snapshot.power)}
        {clocksBlock(snapshot)}
      </div>
    </div>
  );
}