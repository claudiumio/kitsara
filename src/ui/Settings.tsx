import { useEffect, useState } from "react";
import type { CSSProperties, ReactNode } from "react";
import type { LicenseStatus, ThermalStatus } from "../types";
import type {
  AppearanceSettings,
  BlockId,
  BlockLayout,
  BlockSize,
  BlockWidth,
  FontStyle,
  OverviewSettings,
  Settings,
  TraySettings,
} from "../settings";
import { ACCENTS, BLOCK_META, DEFAULT_BLOCKS, DEFAULT_THERMAL, FONT_OPTIONS } from "../settings";
import { HeroIcon, type HeroIconName } from "./icons";
import { LicensePanel } from "./License";

export type SettingsSection = "appearance" | "overview" | "tray" | "license";

const SECTIONS: { id: SettingsSection; label: string; icon: HeroIconName }[] = [
  { id: "appearance", label: "Appearance", icon: "swatch" },
  { id: "overview", label: "Overview", icon: "overview" },
  { id: "tray", label: "Menu bar", icon: "tray" },
  { id: "license", label: "License", icon: "key" },
];

const THERMAL_FIELDS: { key: keyof AppearanceSettings["thermal"]; label: string }[] = [
  { key: "normal", label: "Normal" },
  { key: "atencao", label: "Warm" },
  { key: "quente", label: "Hot" },
  { key: "critico", label: "Critical" },
];

interface Props {
  section: SettingsSection;
  onSection: (section: SettingsSection) => void;
  settings: Settings;
  onChange: (next: Settings) => void;
  license: LicenseStatus;
  onLicenseChanged: (status: LicenseStatus) => void;
  status: ThermalStatus;
}

function Row({ label, note, children }: { label: string; note?: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-6 border-b border-line py-3.5">
      <div className="min-w-0">
        <div className="text-[12.5px] font-medium text-ink">{label}</div>
        {note && <div className="mt-0.5 max-w-[46ch] text-[11.5px] leading-snug text-muted">{note}</div>}
      </div>
      <div className="flex shrink-0 items-center gap-2">{children}</div>
    </div>
  );
}

function Subheading({ children }: { children: ReactNode }) {
  return (
    <h3 className="mt-8 mb-1 font-mono text-[9.5px] uppercase tracking-[0.14em] text-faint">{children}</h3>
  );
}

function Toggle({
  checked,
  onChange,
  label,
  disabled = false,
}: {
  checked: boolean;
  onChange: (value: boolean) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative h-[16px] w-[28px] shrink-0 border transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-35 ${
        checked ? "border-vermilion/70 bg-vermilion/20" : "border-line-strong bg-side-2"
      }`}
    >
      <span
        className={`absolute top-[3px] left-[3px] h-[8px] w-[8px] transition-transform duration-150 ease-[cubic-bezier(0.23,1,0.32,1)] ${
          checked ? "translate-x-[12px] bg-vermilion" : "bg-faint"
        }`}
      />
    </button>
  );
}

function Segmented<T extends string>({
  value,
  options,
  onChange,
  label,
}: {
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
  label: string;
}) {
  return (
    <div role="group" aria-label={label} className="flex border border-line">
      {options.map((option) => {
        const active = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            aria-pressed={active}
            onClick={() => onChange(option.value)}
            className={`h-7 px-2.5 text-[11.5px] transition-colors duration-150 ${
              active ? "bg-side-2 font-medium text-ink" : "text-muted hover:text-ink"
            }`}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}

function ColorInput({
  value,
  onChange,
  label,
}: {
  value: string;
  onChange: (hex: string) => void;
  label: string;
}) {
  return (
    <input
      type="color"
      aria-label={label}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      className="h-7 w-9 cursor-pointer border border-line-strong bg-transparent p-0"
    />
  );
}

function AppearancePanel({
  appearance,
  onChange,
}: {
  appearance: AppearanceSettings;
  onChange: (next: AppearanceSettings) => void;
}) {
  const accentIsPreset = ACCENTS.some((item) => item.hex.toLowerCase() === appearance.accent.toLowerCase());
  return (
    <div>
      <div className="max-w-[58ch]">
        <h2 className="text-[20px] font-semibold leading-none tracking-[-0.02em] text-ink">Appearance</h2>
        <p className="mt-2 text-[12px] leading-relaxed text-muted">
          Colors, type and motion. The temperature colors keep their meaning in every screen.
        </p>
      </div>

      <Subheading>Accent color</Subheading>
      <div className="flex flex-wrap items-center gap-2 border-b border-line py-4">
        {ACCENTS.map((item) => {
          const active = item.hex.toLowerCase() === appearance.accent.toLowerCase();
          return (
            <button
              key={item.hex}
              type="button"
              title={item.name}
              aria-label={`${item.name} accent`}
              aria-pressed={active}
              onClick={() => onChange({ ...appearance, accent: item.hex })}
              className="pressable relative flex h-7 w-7 items-center justify-center border transition-transform duration-150"
              style={{ background: item.hex, borderColor: active ? "var(--color-ink)" : "rgba(242,234,219,0.18)" }}
            >
              {active && <HeroIcon name="check" className="h-3.5 w-3.5 text-black/70" />}
            </button>
          );
        })}
        <span className="mx-1 h-5 w-px bg-line" aria-hidden="true" />
        <ColorInput
          label="Custom accent color"
          value={appearance.accent}
          onChange={(accent) => onChange({ ...appearance, accent })}
        />
        <span className="font-mono text-[10px] uppercase tracking-[0.08em] text-faint">
          {accentIsPreset ? "Custom" : appearance.accent}
        </span>
      </div>

      <Subheading>Temperature colors</Subheading>
      <div className="flex flex-wrap items-center gap-x-6 gap-y-3 border-b border-line py-3.5">
        {THERMAL_FIELDS.map((field) => (
          <label key={field.key} className="flex items-center gap-2 text-[12px] text-muted">
            <ColorInput
              label={`${field.label} temperature color`}
              value={appearance.thermal[field.key]}
              onChange={(hex) => onChange({ ...appearance, thermal: { ...appearance.thermal, [field.key]: hex } })}
            />
            {field.label}
          </label>
        ))}
        <button
          type="button"
          onClick={() => onChange({ ...appearance, thermal: { ...DEFAULT_THERMAL } })}
          className="pressable ml-auto inline-flex h-7 items-center gap-1.5 border border-line px-2.5 text-[11.5px] text-muted hover:border-line-strong hover:text-ink"
        >
          <HeroIcon name="reset" className="h-3.5 w-3.5" />
          Reset
        </button>
      </div>

      <Subheading>Type</Subheading>
      <div className="flex flex-wrap items-stretch gap-2 border-b border-line py-3.5" role="radiogroup" aria-label="Type style">
        {FONT_OPTIONS.map((option) => {
          const active = appearance.font === option.id;
          const previewStyle: CSSProperties =
            option.id === "editorial"
              ? { fontFamily: 'ui-serif, "New York", "Iowan Old Style", Georgia, serif' }
              : option.id === "modern"
                ? { fontFamily: "-apple-system, BlinkMacSystemFont, system-ui, sans-serif" }
                : { fontFamily: 'ui-monospace, "SF Mono", Menlo, monospace' };
          return (
            <button
              key={option.id}
              type="button"
              role="radio"
              aria-checked={active}
              onClick={() => onChange({ ...appearance, font: option.id as FontStyle })}
              className={`flex min-w-[150px] flex-1 flex-col items-start gap-1 border px-3 py-2.5 text-left transition-colors duration-150 ${
                active ? "border-ink/70 bg-side-2" : "border-line hover:border-line-strong"
              }`}
            >
              <span className="text-[22px] leading-none text-ink" style={previewStyle}>
                72.4°
              </span>
              <span className="text-[12px] font-medium text-ink">{option.label}</span>
              <span className="text-[10.5px] text-muted">{option.note}</span>
            </button>
          );
        })}
      </div>

      <Subheading>Motion and atmosphere</Subheading>
      <Row label="Ambient glow" note="Red halo and fine grid in the top corner.">
        <Toggle
          label="Ambient glow"
          checked={appearance.ambient}
          onChange={(ambient) => onChange({ ...appearance, ambient })}
        />
      </Row>
      <Row label="Reacts to temperature" note="The halo grows and brightens as your Mac gets hotter.">
        <Toggle
          label="Reacts to temperature"
          checked={appearance.ambientReactive}
          disabled={!appearance.ambient}
          onChange={(ambientReactive) => onChange({ ...appearance, ambientReactive })}
        />
      </Row>
      <Row label="Interface animations" note="Transitions, chart drawing and meter movement.">
        <Toggle
          label="Interface animations"
          checked={appearance.motion}
          onChange={(motion) => onChange({ ...appearance, motion })}
        />
      </Row>
    </div>
  );
}

function moveBlock(blocks: BlockLayout[], index: number, direction: -1 | 1): BlockLayout[] {
  const target = index + direction;
  if (target < 0 || target >= blocks.length) return blocks;
  const next = blocks.slice();
  [next[index], next[target]] = [next[target], next[index]];
  return next;
}

function OverviewPanel({
  overview,
  onChange,
}: {
  overview: OverviewSettings;
  onChange: (next: OverviewSettings) => void;
}) {
  function patchBlock(id: BlockId, patch: Partial<BlockLayout>) {
    onChange({ ...overview, blocks: overview.blocks.map((b) => (b.id === id ? { ...b, ...patch } : b)) });
  }

  return (
    <div>
      <div className="max-w-[58ch]">
        <h2 className="text-[20px] font-semibold leading-none tracking-[-0.02em] text-ink">Overview</h2>
        <p className="mt-2 text-[12px] leading-relaxed text-muted">
          Arrange the blocks of your Overview. Move a block up or down, choose its width and size, or hide what you
          don't need.
        </p>
      </div>

      <Row
        label="Show layout controls on Overview"
        note="Adds move, resize and hide controls to every block so you can arrange the page in place."
      >
        <Toggle
          label="Show layout controls on Overview"
          checked={overview.customize}
          onChange={(customize) => onChange({ ...overview, customize })}
        />
      </Row>

      <Subheading>Blocks</Subheading>
      <div>
        {overview.blocks.map((block, index) => {
          const meta = BLOCK_META[block.id];
          const canHalf = block.id === "hero" || block.id === "chart";
          return (
            <div key={block.id} className="border-b border-line py-3.5">
              <div className="flex items-center justify-between gap-3">
                <div className="min-w-0">
                  <div className={`flex items-center gap-2 text-[12.5px] font-medium ${block.visible ? "text-ink" : "text-faint"}`}>
                    <span className="font-mono text-[9.5px] tabular-nums text-faint">{String(index + 1).padStart(2, "0")}</span>
                    {meta.label}
                  </div>
                  <div className="mt-0.5 pl-[26px] text-[11.5px] text-muted">{meta.note}</div>
                </div>
                <div className="flex shrink-0 items-center gap-2">
                  {canHalf && (
                    <Segmented<BlockWidth>
                      label={`${meta.label} width`}
                      value={block.width}
                      options={[
                        { value: "half", label: "Half" },
                        { value: "full", label: "Full" },
                      ]}
                      onChange={(width) => patchBlock(block.id, { width })}
                    />
                  )}
                  <button
                    type="button"
                    aria-label={`Move ${meta.label} up`}
                    disabled={index === 0}
                    onClick={() => onChange({ ...overview, blocks: moveBlock(overview.blocks, index, -1) })}
                    className="pressable flex h-7 w-7 items-center justify-center border border-line text-muted hover:border-line-strong hover:text-ink disabled:cursor-not-allowed disabled:opacity-30"
                  >
                    <HeroIcon name="arrowUp" className="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    aria-label={`Move ${meta.label} down`}
                    disabled={index === overview.blocks.length - 1}
                    onClick={() => onChange({ ...overview, blocks: moveBlock(overview.blocks, index, 1) })}
                    className="pressable flex h-7 w-7 items-center justify-center border border-line text-muted hover:border-line-strong hover:text-ink disabled:cursor-not-allowed disabled:opacity-30"
                  >
                    <HeroIcon name="arrowDown" className="h-3.5 w-3.5" />
                  </button>
                  <Toggle
                    label={`Show ${meta.label}`}
                    checked={block.visible}
                    onChange={(visible) => patchBlock(block.id, { visible })}
                  />
                </div>
              </div>
              <div className="mt-2.5 flex items-center gap-2.5 pl-[26px]">
                <span className="font-mono text-[9.5px] uppercase tracking-[0.12em] text-faint">Size</span>
                <Segmented<BlockSize>
                  label={`${meta.label} size`}
                  value={block.size}
                  options={[
                    { value: "sm", label: meta.sizes[0] },
                    { value: "md", label: meta.sizes[1] },
                    { value: "lg", label: meta.sizes[2] },
                  ]}
                  onChange={(size) => patchBlock(block.id, { size })}
                />
              </div>
            </div>
          );
        })}
      </div>

      <button
        type="button"
        onClick={() => onChange({ ...overview, blocks: DEFAULT_BLOCKS.map((block) => ({ ...block })) })}
        className="pressable mt-4 inline-flex h-8 items-center gap-1.5 border border-line-strong px-3 text-[11.5px] font-medium text-muted hover:border-ink hover:text-ink"
      >
        <HeroIcon name="reset" className="h-3.5 w-3.5" />
        Reset layout
      </button>
    </div>
  );
}

const TRAY_SETS: Record<ThermalStatus, { file: string; ms: number; frames: number }> = {
  Normal: { file: "normal", ms: 150, frames: 12 },
  Atencao: { file: "warm", ms: 110, frames: 10 },
  Quente: { file: "hot", ms: 95, frames: 8 },
  Critico: { file: "critical", ms: 75, frames: 8 },
};

const TRAY_DOTS: Record<ThermalStatus, string> = {
  Normal: "🟢",
  Atencao: "🟡",
  Quente: "🟠",
  Critico: "🔴",
};

function TrayPreview({ tray, status }: { tray: TraySettings; status: ThermalStatus }) {
  const set = TRAY_SETS[tray.reactiveFox ? status : "Normal"];
  const [frame, setFrame] = useState(0);
  const animating = tray.showFox && tray.animateFox;

  useEffect(() => {
    setFrame(0);
    if (!animating) return;
    const timer = window.setInterval(() => setFrame((f) => (f + 1) % set.frames), set.ms);
    return () => window.clearInterval(timer);
  }, [animating, set.ms, set.frames, set.file, tray.reactiveFox]);

  return (
    <div className="mt-4 flex h-12 items-center justify-between gap-4 border border-line bg-black/30 px-3.5">
      <span className="font-mono text-[9.5px] uppercase tracking-[0.12em] text-faint">Menu bar preview</span>
      <span className="flex items-center gap-1.5">
        <img
          src={tray.showFox ? `/tray/${set.file}-${animating ? frame : 0}.png` : "/kitsara-128.png"}
          alt=""
          className="h-[18px] w-[18px]"
          draggable={false}
        />
        {tray.showTemperature && (
          <span className="flex items-center gap-1 text-[12.5px] font-medium tabular-nums text-ink">
            {tray.reactiveTemperature && (
              <span aria-hidden className="text-[11px] leading-none">
                {TRAY_DOTS[status]}
              </span>
            )}
            72.4°C
          </span>
        )}
      </span>
    </div>
  );
}

function TrayPanel({
  tray,
  status,
  onChange,
}: {
  tray: TraySettings;
  status: ThermalStatus;
  onChange: (next: TraySettings) => void;
}) {
  return (
    <div>
      <div className="max-w-[58ch]">
        <h2 className="text-[20px] font-semibold leading-none tracking-[-0.02em] text-ink">Menu bar</h2>
        <p className="mt-2 text-[12px] leading-relaxed text-muted">
          Choose what lives next to the clock. Changes apply right away.
        </p>
      </div>

      <TrayPreview tray={tray} status={status} />

      <Subheading>Contents</Subheading>
      <Row label="Temperature" note="Shows the general temperature next to the icon.">
        <Toggle
          label="Show temperature in the menu bar"
          checked={tray.showTemperature}
          onChange={(showTemperature) => onChange({ ...tray, showTemperature })}
        />
      </Row>
      <Row
        label="Temperature reacts to heat"
        note="Adds a colored dot before the number: green when cool, then amber, orange and red as your Mac heats up."
      >
        <Toggle
          label="Temperature reacts to heat"
          checked={tray.reactiveTemperature}
          disabled={!tray.showTemperature}
          onChange={(reactiveTemperature) => onChange({ ...tray, reactiveTemperature })}
        />
      </Row>
      <Row label="Fox icon" note="Kitsara's fox in the menu bar instead of a blank spot.">
        <Toggle
          label="Show fox in the menu bar"
          checked={tray.showFox}
          onChange={(showFox) => onChange({ ...tray, showFox })}
        />
      </Row>

      <Subheading>Fox animation</Subheading>
      <Row label="Animate the fox" note="Gentle idle loop: slow breathing and an occasional blink.">
        <Toggle
          label="Animate the fox"
          checked={tray.animateFox}
          disabled={!tray.showFox}
          onChange={(animateFox) => onChange({ ...tray, animateFox })}
        />
      </Row>
      <Row
        label="React to temperature"
        note="Warm: the fox glances from side to side and glows amber. Hot: it pants with sweat drops and an orange glow. Critical: it shakes, wide-eyed, with drops flying off and a red pulse."
      >
        <Toggle
          label="Fox reacts to temperature"
          checked={tray.reactiveFox}
          disabled={!tray.showFox || !tray.animateFox}
          onChange={(reactiveFox) => onChange({ ...tray, reactiveFox })}
        />
      </Row>
      <p className="mt-3 max-w-[58ch] text-[11.5px] leading-relaxed text-faint">
        Each state has its own loop and glow, drawn from the same thermal colors used in the app. With animation off,
        the fox stays still in its resting pose.
      </p>
    </div>
  );
}

export default function SettingsView({
  section,
  onSection,
  settings,
  onChange,
  license,
  onLicenseChanged,
  status,
}: Props) {
  return (
    <div className="max-w-[700px]">
      <div role="tablist" aria-label="Settings sections" className="flex items-center gap-6 border-b border-line">
        {SECTIONS.map((item) => {
          const active = item.id === section;
          return (
            <button
              key={item.id}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => onSection(item.id)}
              className={`relative flex items-center gap-1.5 pb-2.5 text-[12.5px] transition-colors duration-150 ${
                active ? "font-medium text-ink" : "text-muted hover:text-ink"
              }`}
            >
              <HeroIcon name={item.icon} className={`h-[15px] w-[15px] ${active ? "text-vermilion" : "text-faint"}`} />
              {item.label}
              {active && <span className="absolute inset-x-0 -bottom-px h-[2px] bg-vermilion" />}
            </button>
          );
        })}
      </div>

      <div key={section} className="nav-enter pt-6">
        {section === "appearance" && (
          <AppearancePanel
            appearance={settings.appearance}
            onChange={(appearance) => onChange({ ...settings, appearance })}
          />
        )}
        {section === "overview" && (
          <OverviewPanel
            overview={settings.overview}
            onChange={(overview) => onChange({ ...settings, overview })}
          />
        )}
        {section === "tray" && (
          <TrayPanel tray={settings.tray} status={status} onChange={(tray) => onChange({ ...settings, tray })} />
        )}
        {section === "license" && <LicensePanel status={license} onChanged={onLicenseChanged} />}
      </div>
    </div>
  );
}
