# Kitsara

**Languages:** **English** · [Português (Brasil)](README.pt-BR.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

Kitsara shows the computer's temperature in the menu bar or system tray. It runs on macOS (Apple Silicon) and Linux, and shows the sensors, fans, power, memory pressure, and processes behind the reading. Version **0.1.0**, written in the Blood language. The app is MIT-licensed and has no license key, paywall, or lite mode.

## Benefits

- The current temperature stays visible in the menu bar or tray, colored by state, so you can check it without opening the window.
- The window shows what is producing the heat: per-core temperatures, power by domain, fans, battery, memory pressure, and processes sorted by CPU or memory.
- Storage cleanup moves items to the Trash and records an audit log, so you can trace what was removed. Weekly automatic cleanup is optional and off by default.
- Missing sensors stay empty instead of showing a guessed number. The app only observes and never changes frequency, voltage, or fan speed.
- Every feature is available without paying, and the source is MIT-licensed.

## What it does

- Shows temperature in the menu bar or tray, colored by state: normal, attention, hot, critical. The fox icon and its animation follow the temperature.
- Overview with overall temperature, CPU, GPU, memory, and power consumption; power panel with clocks, fans, battery, and memory pressure.
- Three-minute history and temperature per core: efficiency, performance, and Super Cores on macOS.
- Processes sorted by CPU, memory, or name; sensors with search and filter by group.
- Power consumption by domain and cluster frequencies.
- Native alert when the temperature becomes critical, with a five-minute silence between alerts.
- Storage moves selected items to the Trash, writes an audit log to `cleanup-log.jsonl` with the last 500 entries, and offers optional weekly automatic cleanup, off by default. The optional local AI helper `kitsara-ai` receives only item metadata and suggests explanations and priorities; it never changes risk, selection, or paths. Without the helper, built-in rules do the work.
- Settings for appearance, thermal colors, animations, Overview layout, menu bar, and the contributor badge.
- On Linux, sensors come from `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc`, and `/sys`.

## Why it exists

Kitsara started in December 2026 as a macOS menu bar app for Apple Silicon. It was built for a simple case: the machine heats up during heavy work, and you want to see the temperature at a glance and find out what is using the CPU. The menu bar shows the current thermal state, and the window shows the sensors, power, and processes behind it.

On 2026-12-26 the app was rewritten in Blood and released as open source under MIT, with a Linux port. The earlier Tauri 2 app required a license and had a lite mode; both were removed in the rewrite, as recorded in [ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md). The split between the public app and the private site is recorded in [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

## Name

Kitsara is named after the fennec fox. Its large ears work as heat radiators, which matches the app's focus on temperature. The fox is the default menu bar icon, and its animation changes with the thermal state.

## Download and requirements

The [0.1.0 release](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0) publishes the Linux amd64 package `kitsara_0.1.0_amd64.deb` with its `SHA256SUMS` checksums. It requires Linux amd64 on Ubuntu 24.04+ or Debian 13+ (glibc 2.38 or newer), an X11 display, and a Vulkan driver. This release has no signed macOS binary; on macOS, build from source with the steps below. On Linux you can also build from source or generate the `.deb` package locally.

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

Building from source requires:

- **Blood 0.0.20** on `PATH` (`~/.blood/bin`)
- **Clang**. On Linux, use the repository's Clang wrapper through `BLOOD_CC`; the pinned `ui` 0.0.20 package needs Clang 19 or newer.
- **macOS on Apple Silicon**, or **Linux** with an X11 display and `curl`. On a headless server, run under Xvfb.

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## Build, test, and run

```bash
cd blood
blood pkg fetch                              # downloads the dependencies pinned in package.lock
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # on Linux the window opens by default
```

On macOS without `KITSARA_SHOW`, the app starts with only the menu bar item: left-click opens and closes the window, right-click opens "Open Kitsara" and "Quit Kitsara". On Linux the window opens with the tray icon; closing the window hides it, and without a tray the app quits.

### Debian and Ubuntu package

```bash
cd blood
sudo scripts/install_wgpu.sh    # pinned wgpu-native, installed in /usr/local
scripts/package_deb.sh          # builds dist/kitsara_0.1.0_amd64.deb
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

The package is built on Ubuntu 24.04 and requires glibc 2.38 or newer (Ubuntu 24.04+, Debian 13+).

The CI workflow in `.github/workflows/blood.yml` also builds, installs, and tests this package. It runs `blood pkg fetch`, `blood check`, and `blood test` on Linux for every pull request and on `main`.

## Structure

- `blood/`: the Blood app, with source (`.blood`), native shims (`platform/macos.m`, `platform/linux.c`, `platform/linux_tray.c`), the Clang wrapper, and the Blood tests.
- [`blood/README.md`](blood/README.md): modules, platforms, configuration data, and what is still missing.
- [`GLOSSARY.md`](GLOSSARY.md): domain terms used in the code and documentation.
- [`docs/adr/`](docs/adr/): architecture decisions (Blood app in the public repository, site in the private one; no license, voluntary contributions).

## Limits

- Each chip exposes different sensors. When a sensor does not exist, the app shows it as empty instead of inventing a number.
- The process list shows the top 40 by CPU and the top 15 by memory, not the full list of system processes.
- The app only observes. It does not change frequency, voltage, or fan speed.
- Blood is pre-alpha: its cryptography and TLS library and its runtime are not audited. `blood/package.lock` is pinned to 0.0.20.
- Linux does not have an arm64 package yet, and macOS does not have a signed or notarized bundle yet. Details are in [`blood/README.md`](blood/README.md).

## License

Kitsara is released under the [MIT License](LICENSE). Copyright (c) 2026 Claudio Rocha Júnior.

## Support and contributing

Kitsara is free and open source under MIT. There is no license key, paywall, or lite mode, and every feature is available without paying.

**Voluntary contributions.** Contributions are handled by the Kitsara website, which records one-time or monthly donations through Stripe. The app uses `https://kitsara.app` by default; set `KITSARA_SITE_URL` to point it to another origin. After contributing, open Settings, enter the same email, request a six-digit code, and confirm it to get the contributor badge. Contributions do not unlock features. The website and payment integration live in a separate private repository, as described in [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

**Paid support.** A small optional paid support service is being considered and is not available yet. There is no paid support plan, price, checkout, or support tier today. The app itself remains free and without a paywall.

**Code and issues.** Issues and pull requests are welcome in this repository. Run `blood check` and `blood test` before sending a change. The CI workflow in `.github/workflows/blood.yml` runs `blood pkg fetch`, `blood check`, and `blood test` on Linux for every pull request and on `main`, and builds, installs, and tests the `.deb` package.
