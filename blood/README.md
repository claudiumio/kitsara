# Kitsara em Blood

O Kitsara é escrito na linguagem Blood (anomalyco) neste repositório público. Testado com
Blood 0.0.20. Termos do domínio em [`../GLOSSARY.md`](../GLOSSARY.md).

## O que existe

- **macOS** (`platform/macos.m`): AppleSMC via IOKit, pressão térmica por `notify`, uso de CPU por
  núcleo (`host_processor_info`), processos via `libproc`, memória/swap, bateria por
  IOPowerSources, ventoinhas, potência via IOReport (com fallback por componente), disco, Lixeira
  via `NSFileManager`, Finder, notificações e menu bar com título térmico, ícone da raposa e
  alertas críticos. Cada componente de potência ausente fica indisponível em vez de herdar watts
  do anterior.
- **Linux** (`platform/linux.c` + `linux_telemetry.blood`): `hwmon`, `thermal_zone`,
  `powercap`/`RAPL`, `/proc` e `/sys` para temperaturas, ventoinhas, potência de CPU/GPU,
  bateria, memória, pressão térmica, uso/frequência de CPU e GPU. A pressão térmica usa a pior
  zona legível; núcleos lógicos são agrupados por pacote/core físico (SMT não adjacente); a GPU
  usa percentual 0..100. O fallback EXDEV da Lixeira preserva a cópia e o `.trashinfo` se não
  conseguir remover a origem.
- **Sensores e núcleos**: catálogo com os 1633 rótulos de sensores e descrição por plataforma, mapa
  de núcleos M1–M6 (Base/Pro/Max/Ultra) com tabelas SMC e fallback heurístico, temperaturas por
  núcleo, classificação térmica com histerese e pressão.
- **UI**: Overview, Cores, Processos, Sensores, Potência, Storage e Settings no layout quente e
  plano do app original — abas com ícone e sublinhado de destaque, cartões e botões retos, fonte
  editorial/modern/technical, cores térmicas configuráveis com reset, swatches de destaque,
  preview da menu bar, editor de blocos do Overview (largura Half/Full, três tamanhos,
  visibilidade, ordem e reset), Storage vazio/escaneando/escaneado com aviso de Full Disk Access
  no macOS, Lixeira, histórico, confirmação e resultados, e Settings com o selo de contribuidor
  (e-mail e código de 6 dígitos). Não há licença, paywall nem modo lite: todos os recursos ficam
  disponíveis. A janela inclui o logo do Kitsara, gráfico de 3 minutos, processo com nomes
  completos medidos pela fonte, grade de núcleos e busca/filtro de sensores.
- **Storage** (`storage_worker.blood`, `storage.blood`): worker em background para scan, limpeza,
  limpeza automática e refresh da Lixeira, com progresso e cancelamento preservando o scan
  anterior; cancelamento é respeitado antes do início e durante a fase de IA; orçamento de entradas avisa quando
  interrompe Downloads ou a árvore da home. Regras de risco, áreas protegidas, validação contra
  symlinks e caminhos fora das raízes permitidas, permissões em `permissions.json`, grupos Safe /
  Needs review / Protected / Large, seleção individual/em massa, confirmação e movimentação para
  a Lixeira. Auditoria em `cleanup-log.jsonl` (500 últimas entradas) e snapshots locais do Time
  Machine apenas listados. Limpeza automática semanal opcional, desligada por padrão.
- **IA local opcional** (`ai.blood`): o helper `kitsara-ai` recebe só metadados, explica e prioriza
  itens de revisão/grandes e nunca altera risco, seleção ou caminhos; ausente ou desligado, cai
  nas regras embutidas. O helper não é versionado neste repositório. O caminho aceita
  `KITSARA_AI_HELPER`, procura relativo ao executável no bundle (`resources/ai/kitsara-ai`,
  `ai/kitsara-ai` e `kitsara-ai` ao lado do executável) e, com `KITSARA_AI_DEV=1`, no checkout em
  `blood/resources/ai/kitsara-ai` (da raiz) ou `resources/ai/kitsara-ai` (de `blood/`); precisa
  ser arquivo regular, executável, do usuário/root e sem escrita de grupo/outros.
- **Contribuidor** (`contributor.blood`, `contributor_worker.blood`): o app é livre e não tem
  licença, paywall nem modo lite. Quem fez doação pelo site informa o e-mail em Settings e pede
  um código de 6 dígitos (`POST /api/contributor/request`); depois de confirmado
  (`POST /api/contributor/verify`), o app grava `contributor: true` em `settings.json` e mostra o
  selo de contribuidor na barra lateral e em Settings. O servidor só envia código e confirma para
  e-mail de contribuidor ativo; para os demais a resposta de `/request` é genérica e nenhum e-mail
  sai. As ações rodam em worker fora do loop da UI e as requisições usam `curl -K -` via stdin
  para não expor o corpo em argv. A origem do site vem de `KITSARA_SITE_URL` (padrão
  `https://kitsara.app`). O contrato está em `docs/PROTOCOLO-CONTRIBUIDORES.md` do repositório
  privado do site.
- **Testes**: 106 testes Blood cobrindo SMC, sensores, histórico, topologia/telemetria Linux,
  potência do Overview, disponibilidade de potência, Storage, permissões, IA, workers de Storage,
  contribuidor, limpeza, auditoria, validação de symlinks, comandos da UI, medidores
  (geometria segmentada, preenchimento e transição de valor) e configuração curl via stdin.

## Estrutura

| Arquivo | Conteúdo |
| --- | --- |
| `main.blood` | Loop principal, amostragem de 1 s, workers de Storage e contribuidor, menu bar e janela |
| `ui.blood` | Estado, mensagens e desenho da janela (Overview, abas, Storage, Settings, contribuidor) |
| `ui_common.blood` | Estilos, ícones, componentes visuais compartilhados e medidores/gauge segmentados com transição de valor |
| `ui_overview.blood` | Desenho de Overview, Cores, Processos, Sensores e Potência |
| `ui_tests.blood` | Testes de estado, comandos e reconciliação de eventos da UI |
| `meter_tests.blood` | Testes dos medidores: segmentos, preenchimento exato e spring de valor |
| `telemetry.blood` | Sampler, snapshot, processos, núcleos, bateria, ventoinhas e potência |
| `linux_telemetry.blood` | Leitura Linux via hwmon, thermal, powercap, /proc e /sys |
| `history.blood` / `core_history.blood` | Buffers de 3 minutos do gráfico |
| `sensors.blood` | Catálogo, agrupamento, leitura avaliada e temperatura geral |
| `cores.blood` | Tabelas de núcleos por chip e construção do mapa |
| `thermal.blood` | Limiares, histerese e classificação |
| `smc.blood` | Codificações e leitura do AppleSMC |
| `labels_generated.blood` / `logo_data.blood` | Rótulos dos sensores e logo embutido |
| `storage.blood` | Regras, varredura, validação, plano, limpeza e helpers de seleção |
| `storage_worker.blood` | Worker assíncrono de scan/limpeza/limpeza automática |
| `access.blood` | Memória local de Full Disk Access/permissões e helpers de pasta |
| `ai.blood` | Helper opcional de explicações locais e fallback por regras |
| `audit.blood` | Registro das limpezas em `cleanup-log.jsonl` |
| `trash.blood` | Leitura somente leitura da Lixeira do usuário |
| `snapshots.blood` | Leitura dos snapshots locais do Time Machine |
| `auto.blood` | Limpeza automática semanal e notificação |
| `settings.blood` | Configurações persistentes em JSON |
| `contributor.blood` / `contributor_worker.blood` | Cliente HTTP do fluxo de contribuidor (e-mail + código) e worker assíncrono |
| `format.blood` | Formatação de temperatura, bytes, percentual, tempo e datas |
| `scripts/blood-cc.sh` | Wrapper de Clang para compilar o `ui` 0.0.20 no Linux |
| `platform.blood` + `platform/` | Serviço externo `Platform` e shims C/Objective-C |

## Como rodar

Requer Blood 0.0.20 no `PATH` (`~/.blood/bin`). O alvo macOS precisa de macOS em Apple Silicon
para compilar Objective-C com AppKit, Foundation, IOKit e Security. O alvo Linux precisa de
Clang 19+ (o pacote `ui` 0.0.20 usa `#embed`), `curl` e display X11 (Xvfb em servidor).

```bash
cd blood
blood check
blood test
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui
```

No Linux, quando os headers de UI (XCB/Wayland) estão instalados, o `ui` 0.0.20 pinado compila
`shell_linux.c` com `-fno-gnu-inline-asm`, que bloqueia `UI_LINUX_DEP_LIB`; use o wrapper do
repositório (usa `BLOOD_REAL_CC` se definido, senão `clang-19`, senão `clang`):

```bash
cd blood
export BLOOD_CC="$PWD/scripts/blood-cc.sh"
blood check && blood test && blood build kitsara.main -o /tmp/kitsara-ui
```

Sem `KITSARA_SHOW`, o binário macOS sobe só com o item na barra de menus: clique esquerdo
abre/fecha a janela e clique direito abre "Open Kitsara" e "Quit Kitsara". No Linux a janela abre
por padrão. Com o ícone visível num painel, fechar a janela só a esconde; sem painel, encerra o
app. Se o painel sumir com a janela escondida, ela volta sozinha após 5 s.

### Bandeja no Linux

`platform/linux_tray.c` publica um StatusNotifierItem com menu `com.canonical.dbusmenu`, usando a
`libdbus-1.so.3` do sistema via `dlopen`; sem D-Bus o app roda sem ícone. KDE, XFCE e waybar
suportam o protocolo; o GNOME precisa da extensão AppIndicator. A temperatura ao lado do ícone usa
`XAyatanaLabel`, que só alguns painéis mostram (como o AppIndicator); nos outros ela fica na
primeira linha do menu e na dica do ícone. O protocolo não tem cor de texto.

O teste abaixo roda o binário contra um painel simulado (precisa do `ui` com janela, ou seja, dos
headers e do `wgpu-native`). O CI o roda contra o app instalado pelo `.deb`:

```bash
xvfb-run -a dbus-run-session -- python3 scripts/tray_smoke.py /tmp/kitsara-ui
```

## Dados e configuração

O identificador é `br.com.claudio.kitsara`.

- macOS: `~/Library/Application Support/br.com.claudio.kitsara/` guarda `settings.json` (com o
  selo `contributor`), `storage-settings.json`, `permissions.json` e `cleanup-log.jsonl`.
- Linux: `$XDG_CONFIG_HOME/br.com.claudio.kitsara/` (ou `~/.config/br.com.claudio.kitsara/`)
  guarda `settings.json`, `storage-settings.json` e `permissions.json`; o audit fica em
  `$XDG_DATA_HOME/br.com.claudio.kitsara/cleanup-log.jsonl` (ou
  `~/.local/share/br.com.claudio.kitsara/cleanup-log.jsonl`).

## O que ainda falta

- **macOS**: `blood check`, `blood test` (89/89 naquela rodada) e `blood build` passaram também no macOS arm64;
  o binário subiu e permaneceu ativo num smoke com home isolado. A captura visual desta rodada
  foi feita no Linux/Xvfb, não numa janela macOS.
- **Linux**: a bandeja foi testada com o painel simulado e com o do XFCE em X11; KDE, GNOME,
  waybar e Wayland ainda não. Notificações usam `notify-send` quando disponível.
- **Contribuidor**: o app fala com o site em `https://kitsara.app` (ou `KITSARA_SITE_URL`); o
  deploy do site e dos secrets está pendente no repositório privado.
- **Empacotamento**: `scripts/package_deb.sh` gera o `.deb` amd64 (binário e `libwgpu_native.so` em
  `/usr/lib/kitsara`, atalho e ícone). Faltam o bundle `.app` assinado/notarizado, arm64, outros
  formatos Linux e a publicação em releases.
- **IA**: o caminho feliz com Apple Foundation Models reais não foi exercitado; fallback por
  regras e parser estão testados.
- **Snapshots APFS**: apenas listagem.
- **Dados do protótipo Blood anterior**: a migração cobre os caminhos do app anterior e o
  `cleanup-log.jsonl`; `settings.json` e `storage-audit.jsonl` do protótipo Blood em
  `Kitsara`/`kitsara` não são importados automaticamente.
- **Notificação macOS**: best-effort; fechar o app durante uma chamada de rede do contribuidor
  aguarda o `curl` atual terminar (limite de 10 s), sem bloquear a UI durante o uso.
- **Testes de UI**: os testes automatizados cobrem estado/comandos; a verificação visual foi
  manual em Linux (Xvfb), incluindo Storage e Settings.

Blood é pré-alpha: a biblioteca de criptografia/TLS e o runtime não são auditados, e
`package.lock` está fixado na 0.0.20.
