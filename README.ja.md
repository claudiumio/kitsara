# Kitsara

**言語:** [English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md)

Kitsara は、メニューバーまたはシステムトレイにコンピュータの温度を表示します。macOS（Apple Silicon）と Linux で動作し、読み取り値の背景にあるセンサー、ファン、消費電力、メモリプレッシャー、プロセスを表示します。バージョン **0.1.0**、Blood 言語で書かれています。アプリは MIT ライセンスで、ライセンスキー、ペイウォール、ライトモードはありません。

## 利点

- 現在の温度がメニューバーまたはトレイに常に表示され、状態に応じて色分けされるため、ウィンドウを開かずに確認できます。
- ウィンドウには熱の発生源が表示されます。コアごとの温度、ドメインごとの消費電力、ファン、バッテリー、メモリプレッシャー、CPU またはメモリ順に並んだプロセスです。
- Storage のクリーンアップは項目をゴミ箱に移動し、監査ログを書き込むため、何が削除されたかを追跡できます。毎週の自動クリーンアップは任意で、デフォルトでは無効です。
- センサーがない場合は、推測した数値を表示せず空欄のままにします。アプリは観測のみを行い、周波数、電圧、ファン回転数を変更しません。
- すべての機能を無料で利用でき、ソースコードは MIT ライセンスです。

## 機能

- メニューバーまたはトレイに温度を表示し、状態（通常、注意、高温、危険）に応じて色分けします。キツネのアイコンとアニメーションは温度に応じて変化します。
- Overview には全体の温度、CPU、GPU、メモリ、消費電力があります。電力パネルにはクロック、ファン、バッテリー、メモリプレッシャーがあります。
- 3 分間の履歴とコアごとの温度。macOS では効率コア、性能コア、Super Core があります。
- CPU、メモリ、名前で並べ替えられるプロセス。検索とグループ別フィルター付きのセンサー。
- ドメインごとの消費電力とクラスター周波数。
- 温度が危険になるとネイティブ通知を表示し、通知の間隔は 5 分間空けます。
- Storage は選択した項目をゴミ箱に移動し、監査ログを `cleanup-log.jsonl` に最新 500 件まで書き込み、任意の毎週自動クリーンアップを提供します（デフォルトは無効）。任意のローカル AI ヘルパー `kitsara-ai` は項目のメタデータだけを受け取り、説明と優先度を提案します。リスク、選択、パスを変更することはありません。ヘルパーがない場合は組み込みルールが処理します。
- 外観、温度の色、アニメーション、Overview のレイアウト、メニューバー、コントリビューターバッジの設定。
- Linux では、センサーは `hwmon`、`thermal_zone`、`powercap`/RAPL、`/proc`、`/sys` から取得します。

## 存在する理由

Kitsara は 2026 年 12 月に Apple Silicon 向け macOS のメニューバーアプリとして始まりました。重い作業中にマシンが熱くなったとき、温度をひと目で確認し、どのプロセスが CPU を使っているかを知るためのシンプルなケースに向けて作られました。メニューバーに現在の熱状態を表示し、ウィンドウにその背景にあるセンサー、消費電力、プロセスを表示します。

2026-12-26 にアプリは Blood で書き直され、MIT のオープンソースとして Linux 版とともに公開されました。以前の Tauri 2 アプリはライセンスが必要で、ライトモードもありましたが、書き直しで両方とも削除されました（[ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md)）。公開アプリと非公開サイトの分担は [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md) に記録されています。

## 名前

Kitsara はフェネックにちなんで名付けられました。大きな耳が放熱器のように働くことが、温度に焦点を当てたアプリに合っています。フェネックはデフォルトのメニューバーアイコンで、アニメーションは熱状態に応じて変わります。

## ダウンロードと要件

[リリース 0.1.0](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0)では、Linux amd64 パッケージ `kitsara_0.1.0_amd64.deb` とチェックサムの `SHA256SUMS` を公開しています。Ubuntu 24.04+ または Debian 13+ の Linux amd64（glibc 2.38 以降）、X11 ディスプレイ、Vulkan ドライバーが必要です。このリリースには署名済みの macOS バイナリは含まれていません。macOS では下記の手順でソースからビルドしてください。Linux でもソースからビルドしたり、`.deb` パッケージをローカルで生成したりできます。

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

ソースからビルドする場合の要件:

- **Blood 0.0.20** が `PATH` にあること（`~/.blood/bin`）
- **Clang**。Linux では `BLOOD_CC` を通してリポジトリの Clang ラッパーを使用します。固定された `ui` 0.0.20 パッケージには Clang 19 以降が必要です。
- **Apple Silicon の macOS**、または X11 ディスプレイと `curl` を備えた **Linux**。ヘッドレスサーバーでは Xvfb で実行します。

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## ビルド、テスト、実行

```bash
cd blood
blood pkg fetch                              # package.lock で固定された依存関係をダウンロード
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # Linux ではデフォルトでウィンドウが開く
```

macOS で `KITSARA_SHOW` を指定しない場合、アプリはメニューバーの項目だけを表示して起動します。左クリックでウィンドウを開閉し、右クリックで "Open Kitsara" と "Quit Kitsara" を開きます。Linux ではウィンドウはトレイアイコンと一緒に開きます。ウィンドウを閉じると非表示になり、利用可能なトレイがなければアプリは終了します。

### Debian と Ubuntu のパッケージ

```bash
cd blood
sudo scripts/install_wgpu.sh    # 固定された wgpu-native を /usr/local にインストール
scripts/package_deb.sh          # dist/kitsara_0.1.0_amd64.deb を生成
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

Ubuntu 24.04 で生成したパッケージは glibc 2.38 以降が必要です（Ubuntu 24.04+、Debian 13+）。

`.github/workflows/blood.yml` の CI もこのパッケージをビルド、インストール、テストします。また、すべての pull request と `main` で Linux 上の `blood pkg fetch`、`blood check`、`blood test` を実行します。

## 構成

- `blood/`: Blood アプリ。ソース（`.blood`）、ネイティブシム（`platform/macos.m`、`platform/linux.c`、`platform/linux_tray.c`）、Clang ラッパー、Blood テストを含みます。
- [`blood/README.md`](blood/README.md): モジュール、プラットフォーム、設定データ、まだ不足しているもの。
- [`GLOSSARY.md`](GLOSSARY.md): コードとドキュメントで使うドメイン用語。
- [`docs/adr/`](docs/adr/): アーキテクチャ決定（公開リポジトリの Blood アプリ、非公開リポジトリのサイト、ライセンスなしの自発的な貢献）。

## 制限

- チップごとに公開されるセンサーは異なります。センサーが存在しない場合、アプリは数値をでっち上げず空欄として表示します。
- プロセス一覧は CPU 上位 40 件とメモリ上位 15 件のみで、システム全体のプロセス一覧ではありません。
- アプリは観測のみを行います。周波数、電圧、ファン回転数は変更しません。
- Blood は pre-alpha です。暗号化/TLS ライブラリとランタイムは監査されていません。`blood/package.lock` は 0.0.20 に固定されています。
- Linux にはまだ arm64 パッケージがなく、macOS にはまだ署名・公証済みのバンドルがありません。詳細は [`blood/README.md`](blood/README.md) にあります。

## ライセンス

Kitsara は [MIT ライセンス](LICENSE) で公開されています。Copyright (c) 2026 Claudio Rocha Júnior。

## サポートとコントリビュート

Kitsara は無料のオープンソースソフトウェアで、MIT ライセンスです。ライセンスキー、ペイウォール、ライトモードはなく、すべての機能を無料で利用できます。

**任意の貢献。** 貢献は Kitsara のウェブサイトで扱い、Stripe を通じて一回または毎月の寄付を記録します。アプリはデフォルトで `https://kitsara.app` を使用します。別のオリジンを使う場合は `KITSARA_SITE_URL` で変更できます。貢献後、設定を開き、同じメールアドレスを入力し、6 桁のコードをリクエストして確認するとコントリビューターバッジが表示されます。貢献によって機能が解放されることはありません。ウェブサイトと決済の統合は別の非公開リポジトリにあり、[ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md) に記載されています。

**有料サポート。** 小規模な任意の有料サポートが検討中で、まだ利用できません。現時点で有料サポートプラン、価格、チェックアウト、サポートレベルはありません。アプリ自体は無料のままで、ペイウォールはありません。

**コードと issue。** このリポジトリでは issue と pull request を歓迎します。変更を送る前に `blood check` と `blood test` を実行してください。`.github/workflows/blood.yml` の CI は、すべての pull request と `main` で Linux 上の `blood pkg fetch`、`blood check`、`blood test` を実行し、`.deb` パッケージをビルド、インストール、テストします。
