# Kitsara

**语言：** [English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **简体中文** · [日本語](README.ja.md) · [한국어](README.ko.md)

Kitsara 在菜单栏或系统托盘中显示计算机温度。它支持 macOS（Apple Silicon）和 Linux，并展示读数背后的传感器、风扇、功耗、内存压力和进程。版本 **0.1.0**，使用 Blood 语言编写。应用采用 MIT 许可证，没有许可证密钥、付费墙或精简模式。

## 优势

- 当前温度始终显示在菜单栏或托盘中，并按状态着色，无需打开窗口即可查看。
- 窗口展示热量来源：每个核心的温度、按功耗域划分的功耗、风扇、电池、内存压力，以及按 CPU 或内存排序的进程。
- Storage 清理会把项目移到废纸篓并写入审计日志，方便追踪删除了什么。每周自动清理是可选项，默认关闭。
- 缺少传感器时保持空白，不会显示猜测的数值。应用只进行观察，绝不修改频率、电压或风扇转速。
- 所有功能都无需付费即可使用，源代码采用 MIT 许可证。

## 功能

- 在菜单栏或托盘中显示温度，按状态着色：正常、注意、过热、严重。狐狸图标及其动画会随温度变化。
- Overview 展示总温度、CPU、GPU、内存和功耗；功耗面板展示频率、风扇、电池和内存压力。
- 三分钟历史和每核心温度：macOS 上包括能效核、性能核和 Super Core。
- 进程可按 CPU、内存或名称排序；传感器支持搜索和按组筛选。
- 按功耗域划分的能耗和各集群频率。
- 温度达到严重状态时发送系统通知，两次通知之间静默五分钟。
- Storage 将选中的项目移到废纸篓，把审计日志写入 `cleanup-log.jsonl`（保留最近 500 条），并提供可选的每周自动清理，默认关闭。可选的本地 AI 助手 `kitsara-ai` 只接收项目元数据，给出解释和优先级建议；它绝不会修改风险等级、选择或路径。没有助手时使用内置规则。
- 设置包括外观、温度颜色、动画、Overview 布局、菜单栏和贡献者徽章。
- 在 Linux 上，传感器来自 `hwmon`、`thermal_zone`、`powercap`/RAPL、`/proc` 和 `/sys`。

## 为什么存在

Kitsara 于 2026 年 12 月作为面向 Apple Silicon Mac 的 macOS 菜单栏应用诞生。它针对一个简单的场景：机器在高负载工作时会发热，你想一眼看到温度，并找出哪个进程占用了 CPU。菜单栏显示当前热状态，窗口则展示背后的传感器、功耗和进程。

2026-12-26，应用使用 Blood 重写并以 MIT 开源发布，同时增加了 Linux 版本。此前的 Tauri 2 应用需要许可证，并带有精简模式；重写时两者都被移除，详见 [ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md)。公开应用与私有网站的分工记录在 [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md)。

## 名称

Kitsara 得名于耳廓狐。它的大耳朵能充当散热器，这与应用关注温度的主题相符。狐狸是默认的菜单栏图标，其动画会随热状态变化。

## 下载与要求

[0.1.0 发布版](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0)提供 Linux amd64 软件包 `kitsara_0.1.0_amd64.deb` 和校验和文件 `SHA256SUMS`。它需要 Ubuntu 24.04+ 或 Debian 13+ 上的 Linux amd64（glibc 2.38 或更新版本）、X11 显示和 Vulkan 驱动。此发布版没有签名的 macOS 二进制文件；在 macOS 上，请按下面的步骤从源代码构建。在 Linux 上也可以从源代码构建或在本地生成 `.deb` 包。

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

从源代码构建需要：

- **Blood 0.0.20** 位于 `PATH` 中（`~/.blood/bin`）
- **Clang**。在 Linux 上，通过 `BLOOD_CC` 使用仓库提供的 Clang 包装脚本；固定的 `ui` 0.0.20 包需要 Clang 19 或更新版本。
- **Apple Silicon 上的 macOS**，或带 X11 显示和 `curl` 的 **Linux**。在无显示器的服务器上，请在 Xvfb 下运行。

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## 构建、测试和运行

```bash
cd blood
blood pkg fetch                              # 下载 package.lock 中固定的依赖
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # 在 Linux 上默认打开窗口
```

在 macOS 上不设置 `KITSARA_SHOW` 时，应用只显示菜单栏项目：左键单击打开或关闭窗口，右键单击打开 "Open Kitsara" 和 "Quit Kitsara"。在 Linux 上，窗口会随托盘图标一起打开；关闭窗口会将其隐藏，没有可用托盘时应用会退出。

### Debian 和 Ubuntu 软件包

```bash
cd blood
sudo scripts/install_wgpu.sh    # 固定的 wgpu-native，安装到 /usr/local
scripts/package_deb.sh          # 生成 dist/kitsara_0.1.0_amd64.deb
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

该软件包在 Ubuntu 24.04 上生成，要求 glibc 2.38 或更新版本（Ubuntu 24.04+、Debian 13+）。

`.github/workflows/blood.yml` 中的 CI 也会构建、安装并测试这个软件包。每次 pull request 和 `main` 上，CI 都会在 Linux 运行 `blood pkg fetch`、`blood check` 和 `blood test`。

## 结构

- `blood/`：Blood 应用，包含源代码（`.blood`）、原生适配层（`platform/macos.m`、`platform/linux.c`、`platform/linux_tray.c`）、Clang 包装脚本和 Blood 测试。
- [`blood/README.md`](blood/README.md)：模块、平台、配置数据以及尚缺的部分。
- [`GLOSSARY.md`](GLOSSARY.md)：代码和文档中使用的领域术语。
- [`docs/adr/`](docs/adr/)：架构决策（Blood 应用放在公开仓库，网站放在私有仓库；无许可证，自愿贡献）。

## 限制

- 每个芯片提供的传感器不同。传感器不存在时，应用会留空，而不是编造数值。
- 进程列表只显示按 CPU 排名前 40 和按内存排名前 15 的进程，不是系统全部进程。
- 应用只进行观察，不修改频率、电压或风扇转速。
- Blood 处于 pre-alpha 阶段：其加密/TLS 库和运行时尚未审计。`blood/package.lock` 固定在 0.0.20。
- Linux 还没有 arm64 软件包，macOS 还没有签名或公证的应用包。详情见 [`blood/README.md`](blood/README.md)。

## 许可证

Kitsara 采用 [MIT 许可证](LICENSE)发布。版权所有 (c) 2026 Claudio Rocha Júnior。

## 支持与贡献

Kitsara 是免费开源软件，采用 MIT 许可证。没有许可证密钥、付费墙或精简模式，所有功能都无需付费即可使用。

**自愿贡献。** 贡献通过 Kitsara 网站处理，网站使用 Stripe 记录一次性或每月捐赠。应用默认使用 `https://kitsara.app`；可通过 `KITSARA_SITE_URL` 指向其他源。贡献后，打开设置，输入相同的电子邮件地址，请求六位验证码并确认，即可获得贡献者徽章。贡献不会解锁功能。网站和支付集成位于单独的私有仓库，详见 [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md)。

**付费支持。** 一项小型的可选付费支持正在考虑中，目前尚不可用。目前没有付费支持方案、价格、结账页面或支持等级。应用本身仍然免费，没有付费墙。

**代码与 issue。** 欢迎在本仓库提交 issue 和 pull request。发送更改前请运行 `blood check` 和 `blood test`。`.github/workflows/blood.yml` 中的 CI 会在每次 pull request 和 `main` 上于 Linux 运行 `blood pkg fetch`、`blood check` 和 `blood test`，并构建、安装和测试 `.deb` 软件包。
