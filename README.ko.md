# Kitsara

**언어:** [English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · **한국어**

Kitsara는 메뉴 막대 또는 시스템 트레이에 컴퓨터 온도를 표시합니다. macOS(Apple Silicon)와 Linux에서 실행되며, 측정값 뒤에 있는 센서, 팬, 전력, 메모리 압력, 프로세스를 보여 줍니다. 버전 **0.1.0**, Blood 언어로 작성되었습니다. 앱은 MIT 라이선스이며 라이선스 키, 페이월, 라이트 모드가 없습니다.

## 장점

- 현재 온도가 메뉴 막대나 트레이에 상태별 색으로 항상 표시되어 창을 열지 않고 확인할 수 있습니다.
- 창에서 열의 원인을 확인할 수 있습니다. 코어별 온도, 도메인별 전력, 팬, 배터리, 메모리 압력, CPU 또는 메모리 순으로 정렬된 프로세스입니다.
- Storage 정리는 항목을 휴지통으로 옮기고 감사 로그를 기록하므로 무엇이 삭제되었는지 추적할 수 있습니다. 매주 자동 정리는 선택 사항이며 기본적으로 꺼져 있습니다.
- 센서가 없으면 추측한 숫자를 표시하지 않고 빈칸으로 둡니다. 앱은 관측만 하며 주파수, 전압, 팬 속도를 변경하지 않습니다.
- 모든 기능을 무료로 사용할 수 있으며 소스 코드는 MIT 라이선스입니다.

## 하는 일

- 메뉴 막대나 트레이에 온도를 표시하고 상태별로 색을 입힙니다: 정상, 주의, 뜨거움, 심각. 여우 아이콘과 애니메이션이 온도에 따라 변합니다.
- Overview에 전체 온도, CPU, GPU, 메모리, 전력 소비가 있습니다. 전력 패널에는 클럭, 팬, 배터리, 메모리 압력이 있습니다.
- 3분 기록과 코어별 온도: macOS에서는 효율 코어, 성능 코어, Super Core가 있습니다.
- CPU, 메모리, 이름으로 정렬되는 프로세스; 검색과 그룹 필터가 있는 센서.
- 도메인별 전력 소비와 클러스터 주파수.
- 온도가 심각해지면 기본 알림을 보내며, 알림 사이에 5분간 조용합니다.
- Storage는 선택한 항목을 휴지통으로 옮기고 감사 로그를 `cleanup-log.jsonl`에 최근 500개까지 기록하며, 선택적 매주 자동 정리를 제공합니다(기본적으로 꺼짐). 선택적 로컬 AI 도우미 `kitsara-ai`는 항목 메타데이터만 받고 설명과 우선순위를 제안합니다. 위험도, 선택, 경로는 절대 변경하지 않습니다. 도우미가 없으면 내장 규칙이 처리합니다.
- 외관, 온도 색상, 애니메이션, Overview 레이아웃, 메뉴 막대, 기여자 배지 설정.
- Linux에서는 센서가 `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc`, `/sys`에서 옵니다.

## 존재 이유

Kitsara는 2026년 12월 Apple Silicon용 macOS 메뉴 막대 앱으로 시작했습니다. 무거운 작업 중 기기가 뜨거워질 때 온도를 한눈에 보고 어떤 프로세스가 CPU를 쓰는지 알아보려는 간단한 상황을 위해 만들었습니다. 메뉴 막대는 현재 열 상태를 보여 주고, 창은 그 뒤의 센서, 전력, 프로세스를 보여 줍니다.

2026-12-26에 앱은 Blood로 다시 작성되어 MIT 오픈 소스로 공개되었고 Linux 포트가 추가되었습니다. 이전 Tauri 2 앱은 라이선스가 필요했고 라이트 모드가 있었지만, 재작성에서 둘 다 제거되었습니다([ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md)). 공개 앱과 비공개 사이트의 분리는 [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md)에 기록되어 있습니다.

## 이름

Kitsara는 페넥 여우의 이름을 따왔습니다. 큰 귀가 방열판처럼 작동하는 점이 온도에 초점을 둔 앱과 잘 맞습니다. 여우는 기본 메뉴 막대 아이콘이며, 애니메이션은 열 상태에 따라 변합니다.

## 다운로드 및 요구 사항

[0.1.0 릴리스](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0)에서는 Linux amd64 패키지 `kitsara_0.1.0_amd64.deb`와 체크섬 `SHA256SUMS`를 제공합니다. Ubuntu 24.04+ 또는 Debian 13+의 Linux amd64(glibc 2.38 이상), X11 디스플레이, Vulkan 드라이버가 필요합니다. 이 릴리스에는 서명된 macOS 바이너리가 없습니다. macOS에서는 아래 단계로 소스에서 빌드하세요. Linux에서도 소스에서 빌드하거나 `.deb` 패키지를 로컬에서 생성할 수 있습니다.

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

소스에서 빌드하기 위한 요구 사항:

- **Blood 0.0.20**이 `PATH`에 있음 (`~/.blood/bin`)
- **Clang**. Linux에서는 `BLOOD_CC`를 통해 저장소의 Clang 래퍼를 사용합니다. 고정된 `ui` 0.0.20 패키지는 Clang 19 이상이 필요합니다.
- **Apple Silicon의 macOS** 또는 X11 디스플레이와 `curl`이 있는 **Linux**. 헤드리스 서버에서는 Xvfb에서 실행합니다.

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## 빌드, 테스트, 실행

```bash
cd blood
blood pkg fetch                              # package.lock에 고정된 의존성 다운로드
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # Linux에서는 기본적으로 창이 열림
```

macOS에서 `KITSARA_SHOW`를 설정하지 않으면 앱은 메뉴 막대 항목만으로 시작합니다. 왼쪽 클릭은 창을 열고 닫으며, 오른쪽 클릭은 "Open Kitsara"와 "Quit Kitsara"를 엽니다. Linux에서는 창이 트레이 아이콘과 함께 열립니다. 창을 닫으면 숨겨지고, 사용 가능한 트레이가 없으면 앱이 종료됩니다.

### Debian 및 Ubuntu 패키지

```bash
cd blood
sudo scripts/install_wgpu.sh    # 고정된 wgpu-native를 /usr/local에 설치
scripts/package_deb.sh          # dist/kitsara_0.1.0_amd64.deb 생성
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

Ubuntu 24.04에서 생성된 패키지는 glibc 2.38 이상이 필요합니다(Ubuntu 24.04+, Debian 13+).

`.github/workflows/blood.yml`의 CI도 이 패키지를 빌드, 설치, 테스트합니다. 모든 pull request와 `main`에서 Linux의 `blood pkg fetch`, `blood check`, `blood test`를 실행합니다.

## 구조

- `blood/`: Blood 앱. 소스(`.blood`), 네이티브 심(`platform/macos.m`, `platform/linux.c`, `platform/linux_tray.c`), Clang 래퍼, Blood 테스트가 있습니다.
- [`blood/README.md`](blood/README.md): 모듈, 플랫폼, 설정 데이터, 아직 남은 부분.
- [`GLOSSARY.md`](GLOSSARY.md): 코드와 문서에서 사용하는 도메인 용어.
- [`docs/adr/`](docs/adr/): 아키텍처 결정(공개 저장소의 Blood 앱, 비공개 저장소의 사이트, 라이선스 없음, 자발적 기여).

## 한계

- 칩마다 노출하는 센서가 다릅니다. 센서가 없으면 앱은 숫자를 지어내지 않고 빈칸으로 표시합니다.
- 프로세스 목록은 CPU 상위 40개와 메모리 상위 15개만 보여 주며, 시스템의 전체 프로세스 목록은 아닙니다.
- 앱은 관측만 합니다. 주파수, 전압, 팬 속도를 변경하지 않습니다.
- Blood는 pre-alpha입니다. 암호화/TLS 라이브러리와 런타임은 감사되지 않았습니다. `blood/package.lock`은 0.0.20에 고정되어 있습니다.
- Linux에는 아직 arm64 패키지가 없고, macOS에는 아직 서명 및 공증된 번들이 없습니다. 자세한 내용은 [`blood/README.md`](blood/README.md)에 있습니다.

## 라이선스

Kitsara는 [MIT 라이선스](LICENSE)로 배포됩니다. Copyright (c) 2026 Claudio Rocha Júnior.

## 지원 및 기여

Kitsara는 무료 오픈 소스이며 MIT 라이선스입니다. 라이선스 키, 페이월, 라이트 모드가 없고 모든 기능을 무료로 사용할 수 있습니다.

**자발적 기여.** 기여는 Kitsara 웹사이트에서 처리하며, Stripe를 통해 일회성 또는 월간 기부를 기록합니다. 앱은 기본적으로 `https://kitsara.app`을 사용하며, `KITSARA_SITE_URL`로 다른 오리진을 지정할 수 있습니다. 기여 후 설정을 열고 같은 이메일을 입력한 뒤 6자리 코드를 요청하고 확인하면 기여자 배지가 표시됩니다. 기여는 기능을 잠금 해제하지 않습니다. 웹사이트와 결제 통합은 별도의 비공개 저장소에 있으며 [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md)에 설명되어 있습니다.

**유료 지원.** 소규모의 선택적 유료 지원을 검토 중이며 아직 사용할 수 없습니다. 현재 유료 지원 요금제, 가격, 결제 페이지, 지원 등급은 없습니다. 앱 자체는 계속 무료이며 페이월이 없습니다.

**코드 및 issue.** 이 저장소의 issue와 pull request를 환영합니다. 변경을 보내기 전에 `blood check`와 `blood test`를 실행하세요. `.github/workflows/blood.yml`의 CI는 모든 pull request와 `main`에서 Linux의 `blood pkg fetch`, `blood check`, `blood test`를 실행하고 `.deb` 패키지를 빌드, 설치, 테스트합니다.
