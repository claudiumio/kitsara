export type ThermalStatus = "Normal" | "Atencao" | "Quente" | "Critico";
export type ThermalPressure = "Nominal" | "Moderate" | "Heavy" | "Trapping" | "Sleeping" | "Unknown";
export type SensorGroup = "Cpu" | "Gpu" | "Ssd" | "Battery" | "Board" | "Other";
export type CoreKind = "Performance" | "Efficiency" | "Super" | "Unknown";

export interface CoreReading {
  kind: CoreKind;
  label: string;
  tempC: number | null;
  usage: number | null;
  freqMhz: number | null;
  keys: string[];
}

export interface SensorReading {
  key: string;
  tempC: number;
  label: string | null;
  group: SensorGroup;
  coreLabel: string | null;
}

export interface GroupTemp {
  group: SensorGroup;
  avgC: number | null;
  maxC: number | null;
  hottestKey: string | null;
  count: number;
}

export interface FanReading {
  name: string;
  rpm: number;
  maxRpm: number | null;
}

export interface PowerReading {
  cpuW: number;
  gpuW: number;
  aneW: number;
  ramW: number;
  chipW: number;
  sysW: number;
  displayW: number | null;
  dcInW: number | null;
  cpuUsage: number;
  gpuUsage: number;
  cpuFreqMhz: number;
  gpuFreqMhz: number;
  perfFreqMhz: number | null;
  effFreqMhz: number | null;
  superFreqMhz: number | null;
  memUsed: number;
  memTotal: number;
  swapUsed: number;
  memPressurePct: number | null;
  fans: FanReading[];
  batteryPercent: number | null;
  batteryCharging: boolean;
  batteryPlugged: boolean | null;
}

export interface CoreGap {
  kind: CoreKind;
  cores: number;
  mapped: number;
}

export interface ChipInfo {
  brand: string;
  model: string;
  memoryGb: number;
  gpuCores: number;
  coreGaps: CoreGap[];
}

export interface ProcessReading {
  pid: number;
  name: string;
  cpuPct: number;
  memoryBytes: number;
}

export interface Snapshot {
  seq: number;
  tickMs: number;
  chip: ChipInfo;
  generalC: number | null;
  cpuC: number | null;
  gpuC: number | null;
  groups: GroupTemp[];
  cores: CoreReading[];
  sensors: SensorReading[];
  sensorTotal: number;
  pressure: ThermalPressure;
  power: PowerReading;
  processes: ProcessReading[];
  processTotal: number;
  warnings: string[];
}

export const STATUS_LABEL = {
  Normal: "Normal",
  Atencao: "Warm",
  Quente: "Hot",
  Critico: "Critical",
};

export const STATUS_ADVICE = {
  Normal: "Safe range. Nothing to do right now.",
  Atencao: "Warming up. If it keeps climbing, quit apps you aren't using.",
  Quente: "Near the limit. Your Mac may slow down to protect itself.",
  Critico: "Dangerous temperature. Quit the heaviest apps and let your Mac cool down.",
};

export const STATUS_COLOR = {
  Normal: "var(--color-normal)",
  Atencao: "var(--color-atencao)",
  Quente: "var(--color-quente)",
  Critico: "var(--color-critico)",
};

export const GROUP_LABEL = {
  Cpu: "Processor",
  Gpu: "GPU",
  Ssd: "SSD and storage",
  Battery: "Battery",
  Board: "Board and power",
  Other: "Other",
};

export function tempNumber(value: number): string {
  return value.toFixed(1);
}

export function tempC(value: number): string {
  return `${tempNumber(value)} °C`;
}

export function tempOpt(value: number | null): string {
  return value === null ? "—" : tempC(value);
}

export function watts(value: number): string {
  return `${value < 10 ? value.toFixed(1) : Math.round(value)} W`;
}

export function percent(value: number): string {
  return `${Math.round(value)}%`;
}

export function frequency(mhz: number): string {
  if (mhz >= 1000) return `${(mhz / 1000).toFixed(2)} GHz`;
  return `${mhz} MHz`;
}

export function memory(bytes: number): string {
  const gib = bytes / 1024 ** 3;
  if (gib >= 1) return `${gib.toFixed(1)} GB`;
  return `${Math.round(bytes / 1024 ** 2)} MB`;
}

export type LicenseState = "active" | "expired" | "invalid" | "none";

export interface LicenseStatus {
  state: LicenseState;
  email: string | null;
  plan: string | null;
  licenseId: string | null;
  expiresAt: number | null;
  daysLeft: number | null;
}

export const NO_LICENSE: LicenseStatus = {
  state: "none",
  email: null,
  plan: null,
  licenseId: null,
  expiresAt: null,
  daysLeft: null,
};

export const LICENSE_LABEL: Record<LicenseState, string> = {
  active: "License active",
  expired: "License expired",
  invalid: "License invalid",
  none: "Activate license",
};

export const LICENSE_HINT: Record<LicenseState, string> = {
  active: "active",
  expired: "expired",
  invalid: "invalid",
  none: "activate",
};

export const LICENSE_COLOR: Record<LicenseState, string> = {
  active: "var(--color-normal)",
  expired: "var(--color-atencao)",
  invalid: "var(--color-critico)",
  none: "var(--color-faint)",
};

export function licenseExpiry(expiresAt: number): string {
  return new Date(expiresAt * 1000).toLocaleDateString("en-US", {
    day: "numeric",
    month: "long",
    year: "numeric",
  });
}
