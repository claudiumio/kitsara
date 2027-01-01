# Kitsara

**Sprachen:** [English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

Kitsara zeigt die Temperatur des Computers in der Menüleiste oder im System-Tray. Es läuft auf macOS (Apple Silicon) und Linux und zeigt die Sensoren, Lüfter, Leistung, Speicherdruck und Prozesse hinter dem Messwert. Version **0.1.0**, geschrieben in der Sprache Blood. Die App steht unter der MIT-Lizenz und hat keinen Lizenzschlüssel, keine Paywall und keinen Lite-Modus.

## Vorteile

- Die aktuelle Temperatur bleibt in der Menüleiste oder im Tray sichtbar, eingefärbt nach Zustand, sodass du sie ohne geöffnetes Fenster prüfen kannst.
- Das Fenster zeigt, was die Wärme verursacht: Temperatur pro Kern, Leistung pro Domäne, Lüfter, Akku, Speicherdruck und Prozesse, sortiert nach CPU oder Speicher.
- Die Storage-Bereinigung verschiebt Elemente in den Papierkorb und schreibt ein Prüfprotokoll, sodass du nachvollziehen kannst, was entfernt wurde. Die wöchentliche automatische Bereinigung ist optional und standardmäßig aus.
- Fehlende Sensoren bleiben leer, statt eine geschätzte Zahl anzuzeigen. Die App beobachtet nur und ändert nie Frequenz, Spannung oder Lüfterdrehzahl.
- Alle Funktionen sind ohne Bezahlung verfügbar, und der Quellcode steht unter MIT.

## Was es macht

- Zeigt die Temperatur in der Menüleiste oder im Tray, eingefärbt nach Zustand: normal, Achtung, heiß, kritisch. Das Fuchs-Symbol und seine Animation folgen der Temperatur.
- Overview mit Gesamttemperatur, CPU, GPU, Speicher und Energieverbrauch; Energiebereich mit Taktraten, Lüftern, Akku und Speicherdruck.
- Drei-Minuten-Verlauf und Temperatur pro Kern: Effizienz-, Performance- und Super-Cores unter macOS.
- Prozesse sortiert nach CPU, Speicher oder Namen; Sensoren mit Suche und Filter nach Gruppe.
- Energieverbrauch pro Domäne und Cluster-Frequenzen.
- Native Warnung, wenn die Temperatur kritisch wird, mit fünf Minuten Ruhe zwischen Warnungen.
- Storage verschiebt ausgewählte Elemente in den Papierkorb, schreibt ein Prüfprotokoll in `cleanup-log.jsonl` mit den letzten 500 Einträgen und bietet eine optionale wöchentliche automatische Bereinigung, standardmäßig aus. Der optionale lokale KI-Helfer `kitsara-ai` erhält nur Metadaten der Elemente und schlägt Erklärungen und Prioritäten vor; er ändert nie Risiko, Auswahl oder Pfade. Ohne Helfer erledigen eingebaute Regeln die Arbeit.
- Einstellungen für Erscheinungsbild, thermische Farben, Animationen, Overview-Layout, Menüleiste und das Unterstützer-Abzeichen.
- Unter Linux kommen die Sensoren aus `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc` und `/sys`.

## Warum es existiert

Kitsara entstand im Dezember 2026 als Menüleisten-App für macOS auf Apple Silicon. Es wurde für einen einfachen Fall gebaut: Der Rechner wird bei schwerer Arbeit heiß, und du möchtest die Temperatur auf einen Blick sehen und herausfinden, was die CPU belastet. Die Menüleiste zeigt den aktuellen thermischen Zustand, und das Fenster zeigt die Sensoren, die Leistung und die Prozesse dahinter.

Am 26.12.2026 wurde die App in Blood neu geschrieben und unter MIT als Open Source veröffentlicht, mit einem Linux-Port. Die frühere Tauri-2-App erforderte eine Lizenz und hatte einen Lite-Modus; beides wurde bei der Neufassung entfernt, wie [ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md) festhält. Die Trennung zwischen der öffentlichen App und der privaten Website steht in [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

## Name

Kitsara ist nach dem Fennek benannt. Seine großen Ohren wirken als Wärmeabstrahler, was zum Temperaturschwerpunkt der App passt. Der Fennek ist das Standard-Symbol der Menüleiste, und seine Animation ändert sich mit dem thermischen Zustand.

## Download und Voraussetzungen

Das [Release 0.1.0](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0) veröffentlicht das Linux-amd64-Paket `kitsara_0.1.0_amd64.deb` und die Prüfsummen in `SHA256SUMS`. Es benötigt Linux amd64 auf Ubuntu 24.04+ oder Debian 13+ (glibc 2.38 oder neuer), eine X11-Anzeige und einen Vulkan-Treiber. Dieses Release enthält kein signiertes macOS-Binary; unter macOS baust du die App mit den folgenden Schritten aus dem Quellcode. Unter Linux kannst du auch aus dem Quellcode bauen oder das `.deb`-Paket lokal erzeugen.

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

Für den Bau aus dem Quellcode gelten diese Voraussetzungen:

- **Blood 0.0.20** im `PATH` (`~/.blood/bin`)
- **Clang**. Unter Linux den Clang-Wrapper des Repositorys über `BLOOD_CC` verwenden; das festgelegte Paket `ui` 0.0.20 benötigt Clang 19 oder neuer.
- **macOS auf Apple Silicon** oder **Linux** mit X11-Anzeige und `curl`. Auf einem Server ohne Bildschirm unter Xvfb ausführen.

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## Bauen, testen und starten

```bash
cd blood
blood pkg fetch                              # lädt die in package.lock festgelegten Abhängigkeiten
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # unter Linux öffnet sich das Fenster standardmäßig
```

Unter macOS startet die App ohne `KITSARA_SHOW` nur mit dem Menüleisteneintrag: Linksklick öffnet und schließt das Fenster, Rechtsklick öffnet "Open Kitsara" und "Quit Kitsara". Unter Linux öffnet sich das Fenster mit dem Tray-Symbol; das Schließen des Fensters blendet es aus, und ohne verfügbaren Tray beendet sich die App.

### Paket für Debian und Ubuntu

```bash
cd blood
sudo scripts/install_wgpu.sh    # festgelegtes wgpu-native, installiert in /usr/local
scripts/package_deb.sh          # erzeugt dist/kitsara_0.1.0_amd64.deb
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

Auf Ubuntu 24.04 erzeugt, benötigt das Paket glibc 2.38 oder neuer (Ubuntu 24.04+, Debian 13+).

Die CI in `.github/workflows/blood.yml` erzeugt, installiert und testet dieses Paket ebenfalls. Sie führt `blood pkg fetch`, `blood check` und `blood test` unter Linux bei jedem Pull Request und auf `main` aus.

## Struktur

- `blood/`: die Blood-App mit Quellcode (`.blood`), nativen Shims (`platform/macos.m`, `platform/linux.c`, `platform/linux_tray.c`), dem Clang-Wrapper und den Blood-Tests.
- [`blood/README.md`](blood/README.md): Module, Plattformen, Konfigurationsdaten und was noch fehlt.
- [`GLOSSARY.md`](GLOSSARY.md): Fachbegriffe aus Code und Dokumentation.
- [`docs/adr/`](docs/adr/): Architekturentscheidungen (Blood-App im öffentlichen Repository, Website im privaten; keine Lizenz, freiwillige Beiträge).

## Grenzen

- Jeder Chip stellt andere Sensoren bereit. Wenn ein Sensor nicht existiert, zeigt die App ihn leer an, statt eine Zahl zu erfinden.
- Die Prozessliste zeigt die Top 40 nach CPU und die Top 15 nach Speicher, nicht die vollständige Prozessliste des Systems.
- Die App beobachtet nur. Sie ändert weder Frequenz noch Spannung noch Lüfterdrehzahl.
- Blood ist Pre-Alpha: Die Krypto- und TLS-Bibliothek und die Runtime sind nicht auditiert. `blood/package.lock` ist auf 0.0.20 festgelegt.
- Linux hat noch kein arm64-Paket, und macOS hat noch kein signiertes oder notarisiertes Bundle. Details in [`blood/README.md`](blood/README.md).

## Lizenz

Kitsara steht unter der [MIT-Lizenz](LICENSE). Copyright (c) 2026 Claudio Rocha Júnior.

## Unterstützung und Mitarbeit

Kitsara ist kostenlos und Open Source unter MIT. Es gibt keinen Lizenzschlüssel, keine Paywall und keinen Lite-Modus, und alle Funktionen sind ohne Bezahlung verfügbar.

**Freiwillige Beiträge.** Beiträge laufen über die Kitsara-Website, die einmalige oder monatliche Spenden über Stripe erfasst. Die App nutzt standardmäßig `https://kitsara.app`; mit `KITSARA_SITE_URL` lässt sich eine andere Origin einstellen. Nach einem Beitrag öffnest du die Einstellungen, gibst dieselbe E-Mail-Adresse ein, forderst einen sechsstelligen Code an und bestätigst ihn, um das Unterstützer-Abzeichen zu erhalten. Beiträge schalten keine Funktionen frei. Website und Zahlungsintegration liegen in einem separaten privaten Repository, wie in [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md) beschrieben.

**Bezahlter Support.** Ein kleines optionales Angebot für bezahlten Support wird erwogen und ist noch nicht verfügbar. Derzeit gibt es kein bezahltes Support-Angebot, keinen Preis, keinen Checkout und keine Support-Stufe. Die App selbst bleibt kostenlos und ohne Paywall.

**Code und Issues.** Issues und Pull Requests sind in diesem Repository willkommen. Führe `blood check` und `blood test` aus, bevor du eine Änderung sendest. Die CI in `.github/workflows/blood.yml` führt `blood pkg fetch`, `blood check` und `blood test` unter Linux bei jedem Pull Request und auf `main` aus und erzeugt, installiert und testet auch das `.deb`-Paket.
