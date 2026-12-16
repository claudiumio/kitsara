# Kitsara

Temperatura do Mac na barra de menus. O backend é Rust puro sobre Tauri 2; a interface é React no WKWebView. O nome vem da raposa fennec: as orelhas grandes funcionam como radiadores de calor.

## O que faz

- Mostra a temperatura na barra de menus, colorida pelo estado (normal, atenção, quente, crítico).
- Visão geral com temperatura geral, CPU, GPU, Neural Engine, pressão de memória, ventoinhas e bateria.
- Histórico de 3 minutos e temperatura por núcleo (eficiência, performance e Super Cores).
- Processos ordenados por CPU, memória ou energia; sensores com busca e filtro por grupo.
- Consumo por domínio de energia e frequências dos clusters.
- Aviso nativo quando a temperatura fica crítica, com silêncio de 5 minutos entre avisos.
- Roda como app acessório: sem ícone no Dock; clique no item da barra abre e fecha a janela.
- Licença offline assinada com Ed25519, no formato `KITSARA1....`. Licença vencida não bloqueia o app, só deixa de valer para atualizações e suporte.
- Modo sem licença: mostra só a temperatura geral; o resto (núcleos, processos, sensores, energia) aparece com a licença ativada.
- Configurações (`⌘,`): cor de destaque, cores térmicas, estilo de fonte, halo ambiente, animações, layout do Overview (mover, largura, tamanho e visibilidade dos blocos), menu bar e licença com ativação.
- Menu bar configurável: temperatura ligável/desligável, raposa do Kitsara animada em repouso e animações diferentes conforme a temperatura (normal, morna, quente, crítica).

## Como rodar

Requisitos: macOS 12 ou mais novo em Apple Silicon, Rust stable e Bun.

```bash
bun install
bunx tauri dev     # desenvolvimento
bunx tauri build   # gera o Kitsara.app
open src-tauri/target/release/bundle/macos/Kitsara.app
```

O frontend sozinho roda com `bun run dev` em `http://localhost:1420`, mas sem os dados do Tauri.

## Licenças

O app verifica a licença offline com Ed25519 e embute só a chave pública em `src-tauri/src/license.rs`.

## Arquitetura

- `src-tauri/src/telemetry/`: leitura do SMC (`smc.rs`), amostragem a cada segundo (`sampler.rs`), mapa de núcleos por chip (`chips.rs`), grupos e estado térmico (`analysis.rs`) e pressão de memória (`pressure.rs`).
- `src-tauri/src/main.rs`: janela, tray (título e animação da raposa), notificações, comandos `latest_snapshot`, `toggle_alerts`, `get_settings`, `save_settings`, licença e o evento `snapshot`.
- `src-tauri/src/settings.rs`: preferências em `settings.json` na pasta de configuração do app; o backend interpreta a seção `tray` e preserva `appearance`/`overview` como JSON.
- `src-tauri/icons/tray/`: quadros 36×36 RGBA da raposa (normal, morna, quente, crítica) gerados por `scripts/generate-tray-frames.mjs`; os PNGs equivalentes ficam em `public/tray/` para a prévia nas configurações.
- `src-tauri/src/license.rs`: verificação da licença Ed25519 contra a chave pública embutida.
- `src/`: React 19 + Tailwind v4 + Motion; `App.tsx`, `settings.ts` (modelo, padrões e aplicação dos tokens), `ui/Settings.tsx` e as abas `Overview`, `Cores`, `Processes`, `Sensors` e `Energy`.
- `src-tauri/tauri.conf.json`: janela, ícones e bundle.

## Limites

- Cada chip expõe sensores diferentes; quando um sensor não existe, o app mostra vazio em vez de inventar número.
- O app só observa. Não altera frequência, voltagem nem ventoinha.
- Temperaturas vêm do SMC e do `macmon`; a leitura pode variar alguns graus entre modelos.
