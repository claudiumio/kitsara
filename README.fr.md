# Kitsara

**Langues :** [English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

Kitsara affiche la température de l'ordinateur dans la barre des menus ou la zone de notification. Il fonctionne sur macOS (Apple Silicon) et Linux, et montre les capteurs, ventilateurs, puissance, pression mémoire et processus derrière la lecture. Version **0.1.0**, écrite dans le langage Blood. L'application est sous licence MIT et n'a ni clé de licence, ni paywall, ni mode lite.

## Avantages

- La température actuelle reste visible dans la barre des menus ou la zone de notification, colorée selon l'état, pour la consulter sans ouvrir la fenêtre.
- La fenêtre montre ce qui produit la chaleur : température par cœur, puissance par domaine, ventilateurs, batterie, pression mémoire et processus triés par CPU ou mémoire.
- Le nettoyage de Storage déplace les éléments vers la corbeille et écrit un journal d'audit, pour savoir ce qui a été supprimé. Le nettoyage automatique hebdomadaire est optionnel et désactivé par défaut.
- Les capteurs absents restent vides au lieu d'afficher un nombre inventé. L'application ne fait qu'observer et ne modifie jamais la fréquence, la tension ni la vitesse des ventilateurs.
- Toutes les fonctionnalités sont disponibles sans payer, et le code est ouvert sous MIT.

## Ce qu'il fait

- Affiche la température dans la barre des menus ou la zone de notification, colorée selon l'état : normal, attention, chaud, critique. L'icône du fennec et son animation suivent la température.
- Overview avec température globale, CPU, GPU, mémoire et consommation d'énergie ; panneau d'énergie avec fréquences, ventilateurs, batterie et pression mémoire.
- Historique de trois minutes et température par cœur : efficacité, performance et Super Cores sur macOS.
- Processus triés par CPU, mémoire ou nom ; capteurs avec recherche et filtre par groupe.
- Consommation d'énergie par domaine et fréquences des clusters.
- Alerte native quand la température devient critique, avec cinq minutes de silence entre deux alertes.
- Storage déplace les éléments sélectionnés vers la corbeille, écrit un journal d'audit dans `cleanup-log.jsonl` avec les 500 dernières entrées et propose un nettoyage automatique hebdomadaire optionnel, désactivé par défaut. L'assistant local d'IA optionnel `kitsara-ai` reçoit seulement les métadonnées des éléments et suggère des explications et des priorités ; il ne modifie jamais le risque, la sélection ni les chemins. Sans l'assistant, les règles intégrées font le travail.
- Réglages pour l'apparence, les couleurs thermiques, les animations, la disposition d'Overview, la barre des menus et le badge de contributeur.
- Sous Linux, les capteurs viennent de `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc` et `/sys`.

## Pourquoi il existe

Kitsara est né en décembre 2026 comme application de barre des menus pour macOS sur Apple Silicon. Il a été créé pour un cas simple : la machine chauffe pendant un travail lourd, et vous voulez voir la température d'un coup d'œil et savoir ce qui utilise le CPU. La barre des menus montre l'état thermique actuel, et la fenêtre montre les capteurs, la puissance et les processus derrière.

Le 26/12/2026, l'application a été réécrite en Blood et publiée en logiciel libre sous MIT, avec une version Linux. L'application précédente en Tauri 2 exigeait une licence et avait un mode lite ; les deux ont été supprimés lors de la réécriture, comme indiqué dans l'[ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md). La séparation entre l'application publique et le site privé est décrite dans l'[ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

## Nom

Kitsara doit son nom au fennec. Ses grandes oreilles fonctionnent comme des radiateurs thermiques, ce qui correspond à l'objectif de l'application. Le fennec est l'icône par défaut de la barre des menus, et son animation change selon l'état thermique.

## Téléchargement et prérequis

La [release 0.1.0](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0) publie le paquet Linux amd64 `kitsara_0.1.0_amd64.deb` et ses sommes de contrôle dans `SHA256SUMS`. Il exige Linux amd64 sous Ubuntu 24.04+ ou Debian 13+ (glibc 2.38 ou plus récent), un affichage X11 et un pilote Vulkan. Cette release ne contient pas de binaire macOS signé ; sous macOS, compilez depuis le code source avec les étapes ci-dessous. Sous Linux, vous pouvez aussi compiler depuis le code source ou générer le paquet `.deb` localement.

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

Pour compiler depuis le code source, les prérequis sont :

- **Blood 0.0.20** dans le `PATH` (`~/.blood/bin`)
- **Clang**. Sous Linux, utilisez le wrapper Clang du dépôt via `BLOOD_CC` ; le paquet `ui` 0.0.20 épinglé demande Clang 19 ou plus récent.
- **macOS sur Apple Silicon**, ou **Linux** avec un affichage X11 et `curl`. Sur un serveur sans écran, lancez sous Xvfb.

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## Compiler, tester et lancer

```bash
cd blood
blood pkg fetch                              # télécharge les dépendances épinglées dans package.lock
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # sous Linux, la fenêtre s'ouvre par défaut
```

Sous macOS sans `KITSARA_SHOW`, l'application démarre avec seulement l'élément de la barre des menus : le clic gauche ouvre et ferme la fenêtre, le clic droit ouvre "Open Kitsara" et "Quit Kitsara". Sous Linux, la fenêtre s'ouvre avec l'icône de la zone de notification ; fermer la fenêtre la masque et, sans zone de notification disponible, l'application se ferme.

### Paquet Debian et Ubuntu

```bash
cd blood
sudo scripts/install_wgpu.sh    # wgpu-native épinglé, installé dans /usr/local
scripts/package_deb.sh          # génère dist/kitsara_0.1.0_amd64.deb
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

Généré sur Ubuntu 24.04, le paquet exige glibc 2.38 ou plus récent (Ubuntu 24.04+, Debian 13+).

Le CI dans `.github/workflows/blood.yml` génère, installe et teste aussi ce paquet. Il exécute `blood pkg fetch`, `blood check` et `blood test` sous Linux à chaque pull request et sur `main`.

## Structure

- `blood/` : l'application Blood, avec le code (`.blood`), les shims natifs (`platform/macos.m`, `platform/linux.c`, `platform/linux_tray.c`), le wrapper Clang et les tests Blood.
- [`blood/README.md`](blood/README.md) : modules, plateformes, données de configuration et ce qui manque encore.
- [`GLOSSARY.md`](GLOSSARY.md) : termes du domaine utilisés dans le code et la documentation.
- [`docs/adr/`](docs/adr/) : décisions d'architecture (application Blood dans le dépôt public, site dans le privé ; sans licence, contribution volontaire).

## Limites

- Chaque puce expose des capteurs différents. Quand un capteur n'existe pas, l'application l'affiche vide au lieu d'inventer un nombre.
- La liste des processus montre le top 40 par CPU et le top 15 par mémoire, pas l'ensemble complet du système.
- L'application ne fait qu'observer. Elle ne modifie ni la fréquence, ni la tension, ni la vitesse des ventilateurs.
- Blood est en pré-alpha : la bibliothèque de chiffrement/TLS et le runtime ne sont pas audités. `blood/package.lock` est épinglé à 0.0.20.
- Linux n'a pas encore de paquet arm64, et macOS n'a pas encore de bundle signé ni notarié. Détails dans [`blood/README.md`](blood/README.md).

## Licence

Kitsara est distribué sous la [licence MIT](LICENSE). Copyright (c) 2026 Claudio Rocha Júnior.

## Soutien et contribution

Kitsara est gratuit et libre sous MIT. Il n'y a ni clé de licence, ni paywall, ni mode lite, et toutes les fonctionnalités sont disponibles sans payer.

**Contributions volontaires.** Les contributions passent par le site de Kitsara, qui enregistre les dons uniques ou mensuels via Stripe. L'application utilise `https://kitsara.app` par défaut ; définissez `KITSARA_SITE_URL` pour pointer vers une autre origine. Après avoir contribué, ouvrez les réglages, saisissez le même e-mail, demandez un code à six chiffres et confirmez-le pour obtenir le badge de contributeur. Les contributions ne débloquent aucune fonctionnalité. Le site et l'intégration de paiement vivent dans un dépôt privé séparé, comme décrit dans l'[ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

**Support payant.** Une petite offre de support payant facultatif est à l'étude et n'est pas disponible pour le moment. Il n'existe aujourd'hui ni offre de support payant, ni prix, ni checkout, ni niveau de support. L'application reste gratuite et sans paywall.

**Code et issues.** Les issues et pull requests sont bienvenues dans ce dépôt. Exécutez `blood check` et `blood test` avant d'envoyer une modification. Le CI dans `.github/workflows/blood.yml` exécute `blood pkg fetch`, `blood check` et `blood test` sous Linux à chaque pull request et sur `main`, et génère, installe et teste aussi le paquet `.deb`.
