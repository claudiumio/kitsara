import { invoke } from "@tauri-apps/api/core";

export type FontStyle = "editorial" | "modern" | "technical";
export type BlockId = "hero" | "chart" | "metrics" | "processes";
export type BlockSize = "sm" | "md" | "lg";
export type BlockWidth = "half" | "full";

export interface BlockLayout {
  id: BlockId;
  visible: boolean;
  width: BlockWidth;
  size: BlockSize;
}

export interface AppearanceSettings {
  accent: string;
  thermal: { normal: string; atencao: string; quente: string; critico: string };
  font: FontStyle;
  motion: boolean;
  ambient: boolean;
  ambientReactive: boolean;
}

export interface OverviewSettings {
  customize: boolean;
  blocks: BlockLayout[];
}

export interface TraySettings {
  showTemperature: boolean;
  showFox: boolean;
  animateFox: boolean;
  reactiveFox: boolean;
  reactiveTemperature: boolean;
}

export interface Settings {
  appearance: AppearanceSettings;
  overview: OverviewSettings;
  tray: TraySettings;
}

export const ACCENTS: { name: string; hex: string }[] = [
  { name: "Ember", hex: "#f04b2f" },
  { name: "Amber", hex: "#e3a33f" },
  { name: "Jade", hex: "#4fbf8f" },
  { name: "Tide", hex: "#5c9fe0" },
  { name: "Iris", hex: "#9c8cf2" },
  { name: "Rose", hex: "#e26d9b" },
  { name: "Bone", hex: "#d8cbb6" },
];

export const DEFAULT_THERMAL = {
  normal: "#63c999",
  atencao: "#e3b152",
  quente: "#f08a4b",
  critico: "#ff533d",
};

export const FONT_OPTIONS: { id: FontStyle; label: string; note: string }[] = [
  { id: "editorial", label: "Editorial", note: "Serif numbers, system text" },
  { id: "modern", label: "Modern", note: "System text everywhere" },
  { id: "technical", label: "Technical", note: "Monospaced numbers" },
];

export interface BlockMeta {
  id: BlockId;
  label: string;
  note: string;
  sizes: [string, string, string];
}

export const BLOCK_META: Record<BlockId, BlockMeta> = {
  hero: { id: "hero", label: "Temperature", note: "Big reading, advice and gauge", sizes: ["Compact", "Default", "Large"] },
  chart: { id: "chart", label: "History chart", note: "Last 3 minutes", sizes: ["Short", "Default", "Tall"] },
  metrics: { id: "metrics", label: "Key metrics", note: "Processor, GPU, memory, energy", sizes: ["Small", "Default", "Large"] },
  processes: { id: "processes", label: "Top processes", note: "Who is using the most CPU", sizes: ["3 rows", "5 rows", "8 rows"] },
};

export const DEFAULT_BLOCKS: BlockLayout[] = [
  { id: "hero", visible: true, width: "half", size: "md" },
  { id: "chart", visible: true, width: "half", size: "md" },
  { id: "metrics", visible: true, width: "full", size: "md" },
  { id: "processes", visible: true, width: "full", size: "md" },
];

export const DEFAULT_SETTINGS: Settings = {
  appearance: {
    accent: "#f04b2f",
    thermal: { ...DEFAULT_THERMAL },
    font: "editorial",
    motion: true,
    ambient: true,
    ambientReactive: true,
  },
  overview: {
    customize: false,
    blocks: DEFAULT_BLOCKS.map((block) => ({ ...block })),
  },
  tray: {
    showTemperature: true,
    showFox: true,
    animateFox: true,
    reactiveFox: true,
    reactiveTemperature: false,
  },
};

const HEX = /^#[0-9a-f]{6}$/i;
const SIZES: BlockSize[] = ["sm", "md", "lg"];

function hexOr(value: unknown, fallback: string): string {
  return typeof value === "string" && HEX.test(value) ? value.toLowerCase() : fallback;
}

function boolOr(value: unknown, fallback: boolean): boolean {
  return typeof value === "boolean" ? value : fallback;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/** Aceita qualquer JSON vindo do disco e devolve sempre uma configuração completa e válida. */
export function normalizeSettings(raw: unknown): Settings {
  const root = isRecord(raw) ? raw : {};
  const appearance = isRecord(root.appearance) ? root.appearance : {};
  const thermal = isRecord(appearance.thermal) ? appearance.thermal : {};
  const overview = isRecord(root.overview) ? root.overview : {};
  const tray = isRecord(root.tray) ? root.tray : {};

  const font: FontStyle = appearance.font === "modern" || appearance.font === "technical" ? appearance.font : "editorial";

  const storedBlocks = Array.isArray(overview.blocks) ? overview.blocks : [];
  const blocks: BlockLayout[] = [];
  const seen = new Set<BlockId>();
  for (const entry of storedBlocks) {
    if (!isRecord(entry)) continue;
    const id = entry.id as BlockId;
    if (!(id in BLOCK_META) || seen.has(id)) continue;
    const meta = BLOCK_META[id];
    const size = SIZES.includes(entry.size as BlockSize) ? (entry.size as BlockSize) : "md";
    // Only the temperature and chart blocks can sit side by side at half width.
    const canHalf = meta.id === "hero" || meta.id === "chart";
    const width: BlockWidth = canHalf && entry.width === "half" ? "half" : "full";
    blocks.push({ id, visible: boolOr(entry.visible, true), width, size });
    seen.add(id);
  }
  for (const fallback of DEFAULT_BLOCKS) {
    if (!seen.has(fallback.id)) blocks.push({ ...fallback });
  }

  return {
    appearance: {
      accent: hexOr(appearance.accent, DEFAULT_SETTINGS.appearance.accent),
      thermal: {
        normal: hexOr(thermal.normal, DEFAULT_THERMAL.normal),
        atencao: hexOr(thermal.atencao, DEFAULT_THERMAL.atencao),
        quente: hexOr(thermal.quente, DEFAULT_THERMAL.quente),
        critico: hexOr(thermal.critico, DEFAULT_THERMAL.critico),
      },
      font,
      motion: boolOr(appearance.motion, true),
      ambient: boolOr(appearance.ambient, true),
      ambientReactive: boolOr(appearance.ambientReactive, true),
    },
    overview: {
      customize: boolOr(overview.customize, false),
      blocks,
    },
    tray: {
      showTemperature: boolOr(tray.showTemperature, true),
      showFox: boolOr(tray.showFox, true),
      animateFox: boolOr(tray.animateFox, true),
      reactiveFox: boolOr(tray.reactiveFox, true),
      reactiveTemperature: boolOr(tray.reactiveTemperature, false),
    },
  };
}

function rgb(hex: string): [number, number, number] {
  const value = parseInt(hex.slice(1), 16);
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255];
}

function toHex(r: number, g: number, b: number): string {
  const part = (n: number) => Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, "0");
  return `#${part(r)}${part(g)}${part(b)}`;
}

export function shade(hex: string, factor: number): string {
  const [r, g, b] = rgb(hex);
  return toHex(r * factor, g * factor, b * factor);
}

const SERIF = 'ui-serif, "New York", "Iowan Old Style", "Palatino", Georgia, serif';
const SANS = "-apple-system, BlinkMacSystemFont, system-ui, sans-serif";
const MONO = 'ui-monospace, "SF Mono", Menlo, monospace';

const DISPLAY_FONT: Record<FontStyle, string> = {
  editorial: SERIF,
  modern: SANS,
  technical: MONO,
};

/** Aplica cor de destaque, cores térmicas, fonte e preferências de movimento aos tokens CSS. */
export function applyAppearance(appearance: AppearanceSettings): void {
  const root = document.documentElement;
  const accent = hexOr(appearance.accent, "#f04b2f");
  const [r, g, b] = rgb(accent);
  root.style.setProperty("--color-vermilion", accent);
  root.style.setProperty("--color-vermilion-deep", shade(accent, 0.82));
  root.style.setProperty("--accent-rgb", `${r}, ${g}, ${b}`);
  root.style.setProperty("--color-normal", hexOr(appearance.thermal.normal, DEFAULT_THERMAL.normal));
  root.style.setProperty("--color-atencao", hexOr(appearance.thermal.atencao, DEFAULT_THERMAL.atencao));
  root.style.setProperty("--color-quente", hexOr(appearance.thermal.quente, DEFAULT_THERMAL.quente));
  root.style.setProperty("--color-critico", hexOr(appearance.thermal.critico, DEFAULT_THERMAL.critico));
  root.style.setProperty("--font-serif", DISPLAY_FONT[appearance.font]);
  root.classList.toggle("motion-off", !appearance.motion);
}

export async function fetchSettings(): Promise<Settings> {
  try {
    return normalizeSettings(await invoke<unknown>("get_settings"));
  } catch {
    return normalizeSettings(DEFAULT_SETTINGS);
  }
}

export async function pushSettings(settings: Settings): Promise<void> {
  await invoke("save_settings", { settings });
}
