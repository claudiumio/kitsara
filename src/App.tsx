import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { AnimatePresence, cubicBezier, motion, useReducedMotion } from "motion/react";
import type { LicenseStatus, Snapshot, ThermalStatus } from "./types";
import { LICENSE_COLOR, LICENSE_HINT, NO_LICENSE, STATUS_COLOR, STATUS_LABEL, tempNumber } from "./types";
import { HeroIcon, Icon } from "./ui/icons";
import Overview, { LiteOverview } from "./ui/Overview";
import Cores from "./ui/Cores";
import Processes from "./ui/Processes";
import Sensors from "./ui/Sensors";
import Energy from "./ui/Energy";
import SettingsView, { type SettingsSection } from "./ui/Settings";
import { applyAppearance, DEFAULT_SETTINGS, fetchSettings, pushSettings, type Settings } from "./settings";

type Tab = "overview" | "cores" | "processes" | "sensors" | "energy";
type View = Tab | "settings";

interface NavItem {
  id: Tab;
  label: string;
  title: string;
  subtitle: string;
}

const NAV: NavItem[] = [
  { id: "overview", label: "Overview", title: "Overview", subtitle: "Temperature, usage and power right now." },
  { id: "cores", label: "Cores", title: "Cores", subtitle: "Temperature and usage for each core." },
  { id: "processes", label: "Processes", title: "Processes", subtitle: "What's using CPU and memory right now." },
  { id: "sensors", label: "Sensors", title: "Sensors", subtitle: "SMC readings by chip region." },
  { id: "energy", label: "Energy", title: "Energy", subtitle: "Power, battery, memory and fans." },
];

const EASE_OUT = cubicBezier(0.23, 1, 0.32, 1);
const SIDEBAR_KEY = "kitsara.sidebar";
const NAV_ROW = 36;

const HALO: Record<ThermalStatus, { scale: number; opacity: number }> = {
  Normal: { scale: 1, opacity: 0.85 },
  Atencao: { scale: 1.2, opacity: 0.92 },
  Quente: { scale: 1.45, opacity: 1 },
  Critico: { scale: 1.75, opacity: 1 },
};

function hardwareLines(snapshot: Snapshot): [string, string] {
  const cores = snapshot.cores.length;
  return [
    `${snapshot.chip.brand} · ${snapshot.chip.model}`,
    `${snapshot.chip.memoryGb} GB · ${cores} ${cores === 1 ? "core" : "cores"} · sample ${snapshot.seq} · ${snapshot.tickMs} ms`,
  ];
}

function worstStatus(snapshot: Snapshot): ThermalStatus {
  const hottest = Math.max(snapshot.generalC ?? 0, snapshot.cpuC ?? 0, snapshot.gpuC ?? 0);
  if (hottest >= 100) return "Critico";
  if (hottest >= 90) return "Quente";
  if (hottest >= 80) return "Atencao";
  return "Normal";
}

function Ambient({
  status = "Normal",
  enabled = true,
  reactive = true,
}: {
  status?: ThermalStatus;
  enabled?: boolean;
  reactive?: boolean;
}) {
  if (!enabled) return null;
  const halo = reactive ? HALO[status] : HALO.Normal;
  return (
    <div aria-hidden="true" className="ambient">
      <div className="ambient-field" style={{ transform: `scale(${halo.scale})`, opacity: halo.opacity }}>
        <div className="ambient-glow" />
        <div className="ambient-squares" />
      </div>
    </div>
  );
}

interface SidebarProps {
  compact?: boolean;
  items: NavItem[];
  status: ThermalStatus;
  statusColor: string;
  generalC: number | null;
  tab: View;
  onTab: (tab: Tab) => void;
  counts: Partial<Record<Tab, number>>;
  alerts: boolean;
  onToggleAlerts: () => void;
  license: LicenseStatus;
  onOpenSettings: () => void;
  onToggleSidebar: () => void;
  enter?: boolean;
}

function Sidebar(props: SidebarProps) {
  const {
    compact = false,
    items,
    status,
    statusColor,
    generalC,
    tab,
    onTab,
    counts,
    alerts,
    onToggleAlerts,
    license,
    onOpenSettings,
    onToggleSidebar,
    enter = false,
  } = props;
  const ring = status === "Normal" ? "rgba(242, 234, 219, 0.18)" : statusColor;
  const activeIndex = items.findIndex((item) => item.id === tab);
  const bandIndex = Math.max(0, activeIndex);

  const [tip, setTip] = useState<{ label: string; hint?: string; top: number } | null>(null);
  const tipTimer = useRef<number | null>(null);
  const tipLive = useRef(false);

  const clearTipTimer = useCallback(() => {
    if (tipTimer.current !== null) {
      window.clearTimeout(tipTimer.current);
      tipTimer.current = null;
    }
  }, []);

  const showTip = useCallback(
    (label: string, hint: string | undefined, el: HTMLElement) => {
      const top = el.getBoundingClientRect().top + el.offsetHeight / 2;
      clearTipTimer();
      const show = () => {
        tipLive.current = true;
        setTip({ label, hint, top });
      };
      if (tipLive.current) show();
      else tipTimer.current = window.setTimeout(show, 320);
    },
    [clearTipTimer],
  );

  const hideTip = useCallback(() => {
    clearTipTimer();
    setTip(null);
  }, [clearTipTimer]);

  useEffect(() => clearTipTimer, [clearTipTimer]);

  useEffect(() => {
    if (!compact) {
      clearTipTimer();
      setTip(null);
      tipLive.current = false;
    }
  }, [compact, clearTipTimer]);

  if (compact) {
    return (
      <div className="flex h-full w-[56px] flex-col">
        <div className="flex flex-col items-center gap-2">
          <img
            src="/kitsara-128.png"
            alt=""
            className="h-8 w-8 rounded-[7px]"
            style={{ boxShadow: `0 0 0 1.5px ${ring}` }}
            draggable={false}
          />
          <button
            onClick={onToggleSidebar}
            aria-label="Expand menu"
            aria-expanded={false}
            onMouseEnter={(event) => showTip("Expand menu", "⌘\\", event.currentTarget)}
            onMouseLeave={hideTip}
            onFocus={(event) => showTip("Expand menu", "⌘\\", event.currentTarget)}
            onBlur={hideTip}
            className="pressable flex h-7 w-7 items-center justify-center text-muted transition-colors duration-150 hover:bg-white/[0.05] hover:text-ink"
          >
            <HeroIcon name="expand" className="h-[15px] w-[15px]" />
          </button>
        </div>
        <div aria-hidden="true" className="h-[107px] shrink-0" />

        <nav
          aria-label="Sections"
          className="group/nav relative flex flex-col"
          onMouseLeave={() => {
            tipLive.current = false;
            hideTip();
          }}
        >
          {activeIndex >= 0 && (
            <span
              aria-hidden="true"
              className="pointer-events-none absolute inset-x-0 top-0 h-[36px] bg-side-2 transition-transform duration-200 ease-[cubic-bezier(0.23,1,0.32,1)]"
              style={{ transform: `translateY(${bandIndex * NAV_ROW}px)` }}
            />
          )}
          {items.map((item, index) => {
            const active = tab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => onTab(item.id)}
                aria-label={item.label}
                aria-current={active ? "page" : undefined}
                onMouseEnter={(event) => showTip(item.label, `⌘${index + 1}`, event.currentTarget)}
                onMouseLeave={hideTip}
                onFocus={(event) => showTip(item.label, `⌘${index + 1}`, event.currentTarget)}
                onBlur={hideTip}
                className={`group/item relative flex h-[36px] w-full items-center justify-center focus-visible:-outline-offset-2 ${
                  active ? "" : "hover:bg-white/[0.03]"
                }`}
              >
                <HeroIcon
                  name={item.id}
                  className={`h-[18px] w-[18px] transition-[opacity,transform,color] duration-200 ease-[cubic-bezier(0.23,1,0.32,1)] group-active/item:scale-90 ${
                    active
                      ? "text-vermilion opacity-100"
                      : "text-ink opacity-45 group-hover/nav:opacity-70 group-hover/item:scale-105 group-hover/item:opacity-100"
                  }`}
                />
              </button>
            );
          })}
        </nav>

        <div
          className="mt-auto flex flex-col items-center gap-1 border-t border-line py-3"
          onMouseLeave={() => {
            tipLive.current = false;
            hideTip();
          }}
        >
          <button
            role="switch"
            aria-checked={alerts}
            aria-label="Critical alerts"
            onClick={onToggleAlerts}
            onMouseEnter={(event) => showTip("Critical alerts", alerts ? "on" : "off", event.currentTarget)}
            onMouseLeave={hideTip}
            onFocus={(event) => showTip("Critical alerts", alerts ? "on" : "off", event.currentTarget)}
            onBlur={hideTip}
            className="pressable relative flex h-9 w-9 items-center justify-center hover:bg-white/[0.03]"
          >
            <HeroIcon
              name="bell"
              className={`h-[17px] w-[17px] transition-opacity duration-150 ${alerts ? "text-ink" : "text-faint opacity-60"}`}
            />
            {alerts && <span className="absolute right-[9px] top-[9px] h-[5px] w-[5px] bg-vermilion" />}
          </button>
          <button
            onClick={onOpenSettings}
            aria-label="Settings"
            onMouseEnter={(event) => showTip("Settings", "⌘,", event.currentTarget)}
            onMouseLeave={hideTip}
            onFocus={(event) => showTip("Settings", "⌘,", event.currentTarget)}
            onBlur={hideTip}
            className={`pressable relative flex h-9 w-9 items-center justify-center hover:bg-white/[0.03] ${
              tab === "settings" ? "bg-side-2 text-ink" : ""
            }`}
          >
            <HeroIcon
              name="settings"
              className={`h-[17px] w-[17px] transition-colors duration-150 ${
                tab === "settings" ? "text-vermilion" : "text-muted"
              }`}
            />
            <span
              className="absolute right-[9px] top-[9px] h-[5px] w-[5px]"
              style={{ background: LICENSE_COLOR[license.state] }}
            />
          </button>
        </div>

        {tip && (
          <div
            role="tooltip"
            className="pointer-events-none fixed left-[65px] z-50 -translate-y-1/2"
            style={{ top: tip.top }}
          >
            <div className="tip-enter flex items-center gap-2 whitespace-nowrap bg-panel px-2.5 py-1.5 text-[11.5px] font-medium text-ink shadow-[0_10px_28px_rgba(0,0,0,0.55),0_0_0_1px_rgba(242,234,219,0.13)]">
              {tip.label}
              {tip.hint && <span className="font-mono text-[9.5px] text-faint">{tip.hint}</span>}
            </div>
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="flex h-full w-[224px] flex-col">
      <div className="flex items-center gap-2.5 px-5">
        <img
          src="/kitsara-128.png"
          alt=""
          className="h-8 w-8 rounded-[7px]"
          style={{ boxShadow: `0 0 0 1.5px ${ring}` }}
          draggable={false}
        />
        <div className="min-w-0 flex-1">
          <div className="text-[15px] font-semibold leading-tight tracking-[-0.01em] text-ink">Kitsara</div>
          <div className="mt-0.5 text-[11px] leading-tight text-muted">Mac thermometer</div>
        </div>
        <button
          onClick={onToggleSidebar}
          aria-label="Collapse menu"
          aria-expanded={true}
          title={"Collapse menu (⌘\\)"}
          className="pressable -mr-1.5 flex h-7 w-7 shrink-0 items-center justify-center text-faint transition-colors duration-150 hover:bg-white/[0.05] hover:text-ink"
        >
          <HeroIcon name="collapse" className="h-4 w-4" />
        </button>
      </div>

      <div className="mt-7 px-5">
        <div className="text-[11px] text-muted">Now</div>
        <div className="mt-1 flex items-baseline gap-1">
          <span className="font-serif text-[38px] leading-[0.9] tracking-[-0.03em] tabular-nums text-ink">
            {generalC === null ? "—" : tempNumber(generalC)}
          </span>
          <span className="font-serif text-[16px] text-muted">°C</span>
        </div>
        <div className="mt-2.5 flex items-center gap-2">
          <span className="h-[6px] w-[6px] shrink-0" style={{ background: statusColor }} />
          <span className="text-[12px] font-medium" style={{ color: statusColor }}>
            {STATUS_LABEL[status]}
          </span>
        </div>
      </div>

      <nav aria-label="Sections" className="group/nav relative mt-7 flex flex-col">
        {activeIndex >= 0 && (
          <span
            aria-hidden="true"
            className="pointer-events-none absolute inset-x-0 top-0 h-[36px] bg-side-2 transition-transform duration-200 ease-[cubic-bezier(0.23,1,0.32,1)]"
            style={{ transform: `translateY(${bandIndex * NAV_ROW}px)` }}
          />
        )}
        {items.map((item, index) => {
          const active = tab === item.id;
          const count = counts[item.id];
          return (
            <button
              key={item.id}
              onClick={() => onTab(item.id)}
              aria-current={active ? "page" : undefined}
              style={enter ? { animationDelay: `${index * 35}ms` } : undefined}
              className={`${enter ? "nav-enter " : ""}group/item relative flex h-[36px] items-center gap-2.5 px-5 text-left focus-visible:-outline-offset-2 ${
                active ? "" : "hover:bg-white/[0.03]"
              }`}
            >
              <HeroIcon
                name={item.id}
                className={`h-[17px] w-[17px] shrink-0 transition-[opacity,transform,color] duration-200 ease-[cubic-bezier(0.23,1,0.32,1)] group-active/item:scale-90 ${
                  active
                    ? "text-vermilion opacity-100"
                    : "text-ink opacity-35 group-hover/nav:opacity-65 group-hover/item:scale-105 group-hover/item:opacity-100"
                }`}
              />
              <span
                className={`text-[13px] transition-colors duration-150 ${
                  active ? "font-medium text-ink" : "text-faint group-hover/nav:text-muted group-hover/item:text-ink"
                }`}
              >
                {item.label}
              </span>
              {count !== undefined && (
                <span
                  className={`ml-auto font-mono text-[10px] tabular-nums transition-[color,opacity] duration-150 ${
                    active
                      ? "text-muted opacity-100"
                      : "text-faint opacity-45 group-hover/nav:opacity-85 group-hover/item:text-muted group-hover/item:opacity-100"
                  }`}
                >
                  {count}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      <div className="mt-auto flex flex-col gap-1 border-t border-line px-5 py-4">
        <button
          role="switch"
          aria-checked={alerts}
          aria-label="Critical alerts"
          onClick={onToggleAlerts}
          className="flex w-full items-center justify-between py-1"
        >
          <span className="flex items-center gap-2.5 text-[12px] text-muted">
            <HeroIcon name="bell" className="h-[17px] w-[17px] shrink-0 text-faint" />
            Critical alerts
          </span>
          <span
            className={`relative h-[16px] w-[28px] border transition-colors duration-150 ${
              alerts ? "border-vermilion/70 bg-vermilion/20" : "border-line-strong bg-side-2"
            }`}
          >
            <span
              className={`absolute top-[3px] left-[3px] h-[8px] w-[8px] transition-transform duration-150 ease-[cubic-bezier(0.23,1,0.32,1)] ${
                alerts ? "translate-x-[12px] bg-vermilion" : "bg-faint"
              }`}
            />
          </span>
        </button>
        <button
          onClick={onOpenSettings}
          aria-current={tab === "settings" ? "page" : undefined}
          className={`flex w-full items-center justify-between py-1 ${
            tab === "settings" ? "-mx-2 w-[calc(100%+16px)] bg-side-2 px-2" : ""
          }`}
        >
          <span className="flex items-center gap-2.5 text-[12px] text-muted">
            <HeroIcon
              name="settings"
              className={`h-[17px] w-[17px] shrink-0 ${tab === "settings" ? "text-vermilion" : "text-faint"}`}
            />
            Settings
          </span>
          <span
            className="flex shrink-0 items-center gap-1.5 whitespace-nowrap font-mono text-[9.5px] uppercase tracking-[0.08em]"
            style={{ color: LICENSE_COLOR[license.state] }}
          >
            <span className="h-[5px] w-[5px] shrink-0" style={{ background: LICENSE_COLOR[license.state] }} />
            {LICENSE_HINT[license.state]}
          </span>
        </button>
      </div>
    </div>
  );
}

export default function App() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [tab, setTab] = useState<View>("overview");
  const [alerts, setAlerts] = useState(true);
  const [license, setLicense] = useState<LicenseStatus>(NO_LICENSE);
  const [licenseReady, setLicenseReady] = useState(false);
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  const [settingsReady, setSettingsReady] = useState(false);
  const [settingsSection, setSettingsSection] = useState<SettingsSection>("appearance");
  const [history, setHistory] = useState<number[]>([]);
  const [coreHistory, setCoreHistory] = useState<Record<string, number[]>>({});
  const [sidebarOpen, setSidebarOpen] = useState<boolean>(() => {
    try {
      return window.localStorage.getItem(SIDEBAR_KEY) !== "rail";
    } catch {
      return true;
    }
  });
  const historyRef = useRef<number[]>([]);
  const coreHistoryRef = useRef<Record<string, number[]>>({});
  const lastSeqRef = useRef(-1);
  const returnTabRef = useRef<Tab>("overview");
  const saveTimer = useRef<number | null>(null);
  const reduceMotion = useReducedMotion();

  // Expired licenses keep working for the current version; only missing or invalid keys fall back to the lite view.
  const lite = license.state !== "active" && license.state !== "expired";
  const navItems = lite ? NAV.filter((item) => item.id === "overview") : NAV;

  function ingest(snap: Snapshot) {
    if (snap.seq > 0 && snap.seq <= lastSeqRef.current) return;
    if (snap.seq > 0) lastSeqRef.current = snap.seq;
    setSnapshot(snap);

    if (typeof snap.generalC === "number" && Number.isFinite(snap.generalC)) {
      historyRef.current = [...historyRef.current, snap.generalC].slice(-181);
      setHistory(historyRef.current);
    }

    const next: Record<string, number[]> = { ...coreHistoryRef.current };
    for (const core of snap.cores) {
      if (typeof core.tempC === "number" && Number.isFinite(core.tempC)) {
        next[core.label] = [...(next[core.label] ?? []), core.tempC].slice(-90);
      }
    }
    coreHistoryRef.current = next;
    setCoreHistory(next);
  }

  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    invoke<Snapshot | null>("latest_snapshot")
      .then((snap) => {
        if (snap && !cancelled) ingest(snap);
      })
      .catch(() => {});
    listen<Snapshot>("snapshot", (event) => ingest(event.payload)).then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });
    return () => {
      cancelled = true;
      unlisten?.();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    let cancelled = false;
    invoke<LicenseStatus>("license_status")
      .then((status) => {
        if (!cancelled) setLicense(status);
      })
      .catch(() => {
        if (!cancelled) setLicense(NO_LICENSE);
      })
      .finally(() => {
        if (!cancelled) setLicenseReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    fetchSettings().then((loaded) => {
      if (cancelled) return;
      applyAppearance(loaded.appearance);
      setSettings(loaded);
      setSettingsReady(true);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    applyAppearance(settings.appearance);
  }, [settings.appearance]);

  useEffect(
    () => () => {
      if (saveTimer.current !== null) window.clearTimeout(saveTimer.current);
    },
    [],
  );

  useEffect(() => {
    if (lite && tab !== "overview" && tab !== "settings") setTab("overview");
  }, [lite, tab]);

  useEffect(() => {
    try {
      window.localStorage.setItem(SIDEBAR_KEY, sidebarOpen ? "open" : "rail");
    } catch {
      // no persistence when local storage is unavailable
    }
  }, [sidebarOpen]);

  const toggleSidebar = useCallback(() => setSidebarOpen((open) => !open), []);

  // Optimistic update: the UI applies at once and the backend gets the new settings after a short pause.
  const updateSettings = useCallback((next: Settings) => {
    setSettings(next);
    if (saveTimer.current !== null) window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(() => {
      saveTimer.current = null;
      pushSettings(next).catch(() => {});
    }, 140);
  }, []);

  const openSettings = useCallback((section?: SettingsSection) => {
    if (section) setSettingsSection(section);
    setTab((current) => {
      if (current !== "settings") returnTabRef.current = current;
      return "settings";
    });
  }, []);

  const handleTab = useCallback((next: Tab) => {
    returnTabRef.current = next;
    setTab(next);
  }, []);

  const closeSettings = useCallback(() => {
    setTab(returnTabRef.current);
  }, []);

  const handleLicenseChanged = useCallback((status: LicenseStatus) => setLicense(status), []);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        const target = event.target as HTMLElement | null;
        const editing =
          target !== null && (target.tagName === "TEXTAREA" || target.tagName === "INPUT" || target.tagName === "SELECT");
        if (tab === "settings" && !editing) {
          event.preventDefault();
          closeSettings();
        }
        return;
      }
      if (!(event.metaKey || event.ctrlKey) || event.altKey) return;
      if (event.key === ",") {
        event.preventDefault();
        if (tab === "settings") closeSettings();
        else openSettings();
        return;
      }
      if (event.key === "\\") {
        event.preventDefault();
        toggleSidebar();
        return;
      }
      const index = Number(event.key);
      if (!Number.isInteger(index) || index < 1 || index > NAV.length) return;
      if (lite && index !== 1) return;
      event.preventDefault();
      returnTabRef.current = NAV[index - 1].id;
      setTab(NAV[index - 1].id);
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [toggleSidebar, lite, tab, openSettings, closeSettings]);

  async function toggleAlerts() {
    try {
      const next = await invoke<boolean>("toggle_alerts");
      setAlerts(next);
    } catch {
      // keep the current state if the backend does not answer
    }
  }

  if (!snapshot || !licenseReady || !settingsReady) {
    return (
      <div data-tauri-drag-region className="relative isolate flex h-full items-center justify-center bg-bg">
        <Ambient enabled={settings.appearance.ambient} reactive={false} />
        <div className="w-[280px]">
          <div className="text-[11px] text-muted">Kitsara · Mac thermometer</div>
          <div className="mt-2 text-[21px] font-semibold tracking-[-0.02em] text-ink">Reading your Mac's sensors…</div>
          <div className="mt-1.5 text-[12.5px] text-muted">The first reading takes about a second.</div>
          <div className="mt-4 h-px w-full bg-line">
            <div className="h-full w-1/3 animate-pulse bg-vermilion" />
          </div>
        </div>
      </div>
    );
  }

  const isSettings = tab === "settings";
  const current = NAV.find((item) => item.id === tab) ?? NAV[0];
  const status = worstStatus(snapshot);
  const statusColor = STATUS_COLOR[status];
  const lines = hardwareLines(snapshot);
  const counts: Partial<Record<Tab, number>> = {
    cores: snapshot.cores.length,
    processes: snapshot.processTotal,
    sensors: snapshot.sensorTotal,
  };
  const title = isSettings ? "Settings" : current.title;
  const subtitle = isSettings
    ? "Colors, type, Overview layout, menu bar and license."
    : lite
      ? "General temperature at a glance."
      : current.subtitle;

  return (
    <div className="relative flex h-full bg-bg text-ink">
      <aside
        data-tauri-drag-region
        className="flex shrink-0 flex-col overflow-hidden bg-side pt-10 transition-[width] duration-200 ease-[cubic-bezier(0.23,1,0.32,1)]"
        style={{ width: sidebarOpen ? 224 : 56 }}
      >
        <Sidebar
          compact={!sidebarOpen}
          items={navItems}
          status={status}
          statusColor={statusColor}
          generalC={snapshot.generalC}
          tab={tab}
          onTab={handleTab}
          counts={counts}
          alerts={alerts}
          onToggleAlerts={toggleAlerts}
          license={license}
          onOpenSettings={() => openSettings()}
          onToggleSidebar={toggleSidebar}
          enter={sidebarOpen}
        />
      </aside>

      <main className="relative isolate flex min-w-0 flex-1 flex-col">
        <Ambient
          status={status}
          enabled={settings.appearance.ambient}
          reactive={settings.appearance.ambientReactive}
        />
        <header
          data-tauri-drag-region
          className="flex items-end justify-between gap-6 border-b border-line px-9 pb-4 pt-10"
        >
          <div className="flex min-w-0 items-baseline gap-3">
            <h1 className="shrink-0 text-[16px] font-semibold tracking-[-0.01em] text-ink">{title}</h1>
            <p className="truncate text-[12px] text-muted">{subtitle}</p>
          </div>
          <div className="shrink-0 text-right font-mono text-[10px] leading-[1.55] tabular-nums text-faint">
            <div className="text-muted">{lines[0]}</div>
            <div>{lines[1]}</div>
          </div>
        </header>

        <div className="min-h-0 flex-1 overflow-y-auto px-9 pb-9 pt-6">
          {snapshot.warnings.length > 0 && (
            <div className="mb-5 space-y-1.5">
              {snapshot.warnings.map((warning, i) => (
                <div
                  key={`${i}-${warning}`}
                  className="flex items-start gap-2.5 border border-atencao/40 bg-atencao/[0.07] px-3 py-2 text-[12px] leading-snug text-atencao"
                >
                  <Icon name="alert" className="mt-px h-3.5 w-3.5 shrink-0" />
                  <span>{warning}</span>
                </div>
              ))}
            </div>
          )}

          <AnimatePresence mode="wait" initial={false}>
            <motion.div
              key={`${tab}-${lite ? "lite" : "full"}`}
              initial={reduceMotion ? false : { opacity: 0, y: 4 }}
              animate={{ opacity: 1, y: 0 }}
              exit={reduceMotion ? { opacity: 1 } : { opacity: 0, transition: { duration: 0.1, ease: EASE_OUT } }}
              transition={{ duration: 0.16, ease: EASE_OUT }}
            >
              {tab === "settings" && (
                <SettingsView
                  section={settingsSection}
                  onSection={setSettingsSection}
                  settings={settings}
                  onChange={updateSettings}
                  license={license}
                  onLicenseChanged={handleLicenseChanged}
                  status={status}
                />
              )}
              {tab === "overview" &&
                (lite ? (
                  <LiteOverview temp={snapshot.generalC} onActivate={() => openSettings("license")} />
                ) : (
                  <Overview
                    snapshot={snapshot}
                    history={history}
                    onShowProcesses={() => handleTab("processes")}
                    overview={settings.overview}
                    onOverviewChange={(overview) => updateSettings({ ...settings, overview })}
                  />
                ))}
              {!lite && tab === "cores" && <Cores snapshot={snapshot} coreHistory={coreHistory} />}
              {!lite && tab === "processes" && <Processes snapshot={snapshot} />}
              {!lite && tab === "sensors" && <Sensors snapshot={snapshot} />}
              {!lite && tab === "energy" && <Energy snapshot={snapshot} />}
            </motion.div>
          </AnimatePresence>
        </div>
      </main>
    </div>
  );
}
