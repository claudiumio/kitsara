# Glossário

Termos do domínio usados no código e na documentação do Kitsara. Termos e caminhos de arquivo
referem-se a [`blood/`](blood/README.md).

## Sensores e térmica

- **Sensor**: leitura nomeada de um componente (temperatura, ventoinha, potência, bateria) exposta
  pelo sistema. O catálogo de rótulos fica em `labels_generated.blood`; sensor ausente aparece
  vazio, nunca é inventado.
- **Chip**: modelo do Apple Silicon (M1–M6, Base/Pro/Max/Ultra) usado para escolher as tabelas de
  SMC em `cores.blood`.
- **Core**: núcleo de CPU. No macOS, cada núcleo é eficiência (E), performance (P) ou Super (S)
  Core; no Linux, os núcleos lógicos são agrupados por pacote e core físico, com SMT não adjacente.
- **Mapa de núcleos** (`cores.blood`): associa núcleos lógicos a core físico, tipo e temperatura
  por core, com fallback heurístico quando o chip não tem tabela.
- **Thermal state** (`thermal.blood`): classificação da temperatura geral em normal, atenção,
  quente e crítico, com histerese para não oscilar entre faixas.
- **Thermal pressure**: sinal de pressão térmica do sistema. No macOS vem do `notify`; no Linux é
  aproximado pelos trip points de `thermal_zone` e pode ficar indisponível.
- **Memory pressure**: no macOS, percentual derivado de `kern.memorystatus_level` (`100 - nível`),
  exibido como Low/Moderate/High. No Linux, `/proc/pressure/memory` fornece o `some avg10`
  (fração do tempo com tarefas em stall de memória na janela de 10 s), exibido como Memory stall
  (PSI) sem os limiares do macOS.
- **Snapshot** (`telemetry.blood`): retrato de uma amostragem de 1 s, consumido pela UI e pelo
  histórico de 3 minutos.

## Interface

- **Overview**: tela de resumo com temperatura geral, CPU, GPU, memória, ventoinhas e bateria;
  seus blocos podem ser reordenados e ocultados em Settings.
- **Menu bar / tray**: item na barra de menus do macOS (título térmico, ícone da raposa e alertas)
  ou ícone de bandeja no Linux (StatusNotifierItem, em `platform/linux_tray.c`).
- **Selo de contribuidor**: indicador `Contributor` na barra lateral e em Settings, exibido quando
  `contributor: true` está em `settings.json`.
- **Worker**: loop em background que tira operações pesadas do loop da UI: `storage_worker.blood`
  (scan e limpeza) e `contributor_worker.blood` (pedidos de código e verificação).

## Storage

- **Storage** (`storage.blood`, `storage_worker.blood`): subsistema de limpeza de disco. O scan não
  escreve nada e classifica itens em Safe, Needs review, Protected e Large.
- **Lixeira**: destino de toda limpeza; o app move para a Lixeira e nunca apaga permanentemente.
- **Auditoria**: registro das limpezas em `cleanup-log.jsonl` (500 últimas entradas).
- **Limpeza automática**: move itens Safe para a Lixeira uma vez por semana quando ligada em
  Settings; desligada por padrão.
- **IA local**: helper externo opcional `kitsara-ai` (`ai.blood`) que recebe só metadados de itens
  e sugere explicações; nunca altera risco, seleção ou caminhos. Sem helper ou desligada, o app
  usa as regras embutidas.

## Contribuição

- **Contribuidor**: pessoa que fez uma doação avulsa ou mensal pelo site. O app não tem licença,
  paywall nem modo lite; quem contribui informa o e-mail em Settings, recebe um código de 6
  dígitos por e-mail, confirma o código e ganha o selo. O contrato dos endpoints está em
  `docs/PROTOCOLO-CONTRIBUIDORES.md` no repositório privado do site.
- **Platform**: serviço externo (`platform.blood` + `platform/macos.m` e `platform/linux.c`),
  única fronteira de chamadas nativas (`ks_*`) com o sistema operacional.

## Termos aposentados

- **Licença**, **KITSARA1**, **KITSARA2**, **modo lite**: existiam no app Tauri 2 anterior, que
  virou histórico no repositório privado do site. Não existem no app Blood atual.
