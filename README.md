# Kitsara

Temperatura do Mac na barra de menus — e, na reescrita, também no Linux. O nome vem da raposa fennec: as orelhas grandes funcionam como radiadores de calor.

O app está sendo reescrito na linguagem **Blood**; a implementação principal vive em [`blood/`](blood/README.md). O app anterior em Tauri 2 (Rust + React) continua em `src/` e `src-tauri/` como referência durante a transição.

## O que faz

- Mostra a temperatura na barra de menus, colorida pelo estado (normal, atenção, quente, crítico), com ícone da raposa e animação conforme a temperatura.
- Visão geral com temperatura geral, CPU, GPU, pressão de memória, ventoinhas e bateria.
- Histórico de 3 minutos e temperatura por núcleo (eficiência, performance e Super Cores).
- Processos ordenados por CPU, memória ou energia; sensores com busca e filtro por grupo.
- Consumo por domínio de energia e frequências dos clusters.
- Aviso nativo quando a temperatura fica crítica, com silêncio de 5 minutos entre avisos.
- Roda como app acessório no macOS: sem ícone no Dock; clique no item da barra abre e fecha a janela.
- Licenças `KITSARA1` offline (Ed25519) e `KITSARA2` com login por código de e-mail; o app embute só a chave pública.
- Storage com limpeza para a Lixeira, auditoria em `cleanup-log.jsonl`, permissões e limpeza automática semanal opcional, trancado no modo sem licença.
- Configurações: cor de destaque, cores térmicas, estilo de fonte, halo ambiente, animações, layout do Overview, menu bar e licença.

No Linux, sensores vêm de `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc` e `/sys`. Detalhes de cada módulo, plataformas e pendências ficam em [`blood/README.md`](blood/README.md).

## Como construir e testar

Requisitos: Blood 0.0.20 no `PATH` (`~/.blood/bin`), Clang para o alvo Linux e macOS em Apple Silicon para o alvo macOS. No Linux, use o wrapper de Clang do repositório (`BLOOD_CC`) quando os headers XCB/Wayland estiverem instalados.

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"

cd blood
blood pkg fetch                       # baixa as dependências travadas em package.lock
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
```

O CI em `.github/workflows/blood.yml` roda `blood check` e `blood test` no Linux a cada pull request e em `main`.

## Licenças

O app verifica a licença offline com Ed25519 e embute só a chave pública (`LICENSE_PUBLIC_KEY_B64` em `blood/license.blood` e `PUBLIC_KEY_B64` em `src-tauri/src/license.rs`). Chave privada e emissor nunca entram no repositório.

## Estrutura

- `blood/`: reescrita em Blood — código, shims nativos (`platform/macos.m`, `platform/linux.c`), wrapper de Clang e 105 testes. Ver [`blood/README.md`](blood/README.md).
- `src/` e `src-tauri/`: app Tauri 2 anterior, mantido como referência durante a transição.
  - `src-tauri/src/telemetry/`: leitura do SMC (`smc.rs`), amostragem a cada segundo (`sampler.rs`), mapa de núcleos por chip (`chips.rs`), grupos e estado térmico (`analysis.rs`) e pressão de memória (`pressure.rs`).
  - `src-tauri/src/main.rs`: janela, tray, notificações, comandos e licença.
  - `src/`: React 19 + Tailwind v4 + Motion.
- `scripts/`: geração dos quadros da raposa e scripts do app anterior.
- `assets/`: ícone e fontes.

### App Tauri anterior (legado)

```bash
bun install
bunx tauri dev     # desenvolvimento
bunx tauri build   # gera o Kitsara.app
```

Requisitos: macOS 12 ou mais novo em Apple Silicon, Rust stable e Bun.

## Limites

- Cada chip expõe sensores diferentes; quando um sensor não existe, o app mostra vazio em vez de inventar número.
- O app só observa. Não altera frequência, voltagem nem ventoinha.
- Blood é pré-alpha: biblioteca de criptografia/TLS e runtime não são auditados. `blood/package.lock` está fixado na 0.0.20.
- No Linux ainda faltam o ícone de bandeja/SNI, o login `KITSARA2` (sem ponte com Secret Service) e empacotamento; no macOS faltam bundle assinado/notarizado. Ver [`blood/README.md`](blood/README.md).
