# Kitsara

**Idiomas:** [English](README.md) · **Português (Brasil)** · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

Kitsara mostra a temperatura do computador na barra de menus ou na bandeja do sistema. Roda em macOS (Apple Silicon) e Linux, e mostra os sensores, ventoinhas, potência, pressão de memória e processos por trás da leitura. Versão **0.1.0**, escrito na linguagem Blood. O app tem licença MIT e não tem chave de licença, paywall nem modo lite.

## Benefícios

- A temperatura atual fica visível na barra de menus ou na bandeja, colorida pelo estado, para consultar sem abrir a janela.
- A janela mostra o que está produzindo o calor: temperatura por núcleo, potência por domínio, ventoinhas, bateria, pressão de memória e processos ordenados por CPU ou memória.
- A limpeza do Storage move itens para a Lixeira e grava um log de auditoria, para você rastrear o que foi removido. A limpeza automática semanal é opcional e vem desligada por padrão.
- Sensores ausentes ficam vazios em vez de mostrar um número chutado. O app só observa e nunca altera frequência, voltagem nem velocidade de ventoinha.
- Todos os recursos ficam disponíveis sem pagar, e o código é aberto com licença MIT.

## O que faz

- Mostra a temperatura na barra de menus ou na bandeja, colorida pelo estado: normal, atenção, quente, crítico. O ícone da raposa e a animação acompanham a temperatura.
- Overview com temperatura geral, CPU, GPU, memória e consumo de energia; painel de energia com clocks, ventoinhas, bateria e pressão de memória.
- Histórico de três minutos e temperatura por núcleo: eficiência, performance e Super Cores no macOS.
- Processos ordenados por CPU, memória ou nome; sensores com busca e filtro por grupo.
- Consumo de energia por domínio e frequências dos clusters.
- Aviso nativo quando a temperatura fica crítica, com cinco minutos de silêncio entre avisos.
- O Storage move os itens selecionados para a Lixeira, grava um log de auditoria em `cleanup-log.jsonl` com as últimas 500 entradas e oferece limpeza automática semanal opcional, desligada por padrão. O helper opcional de IA local `kitsara-ai` recebe só metadados dos itens e sugere explicações e prioridades; nunca altera risco, seleção nem caminhos. Sem o helper, as regras embutidas fazem o trabalho.
- Configurações de aparência, cores térmicas, animações, layout do Overview, barra de menus e selo de contribuidor.
- No Linux, os sensores vêm de `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc` e `/sys`.

## Por que existe

O Kitsara começou em dezembro de 2026 como um app de barra de menus para macOS em Apple Silicon. Foi criado para um caso simples: a máquina esquenta durante trabalho pesado, e você quer ver a temperatura de relance e descobrir o que está usando a CPU. A barra de menus mostra o estado térmico atual, e a janela mostra os sensores, a potência e os processos por trás dele.

Em 26/12/2026 o app foi reescrito em Blood e publicado como código aberto sob MIT, com uma versão para Linux. O app Tauri 2 anterior exigia licença e tinha modo lite; os dois foram removidos na reescrita, como registra o [ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md). A separação entre o app público e o site privado está no [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

## Nome

Kitsara vem da raposa fennec. As orelhas grandes funcionam como radiadores de calor, o que combina com o foco do app em temperatura. A raposa é o ícone padrão da barra de menus, e a animação muda conforme o estado térmico.

## Download e requisitos

A [release 0.1.0](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0) publica o pacote Linux amd64 `kitsara_0.1.0_amd64.deb` e os checksums em `SHA256SUMS`. Ele exige Linux amd64 em Ubuntu 24.04+ ou Debian 13+ (glibc 2.38 ou mais nova), display X11 e driver Vulkan. Esta release não traz binário macOS assinado; no macOS, compile a partir do código com os passos abaixo. No Linux você também pode compilar a partir do código ou gerar o pacote `.deb` localmente.

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

Para compilar a partir do código, os requisitos são:

- **Blood 0.0.20** no `PATH` (`~/.blood/bin`)
- **Clang**. No Linux, use o wrapper de Clang do repositório via `BLOOD_CC`; o pacote `ui` 0.0.20 fixado exige Clang 19 ou mais novo.
- **macOS em Apple Silicon** ou **Linux** com display X11 e `curl`. Em servidor sem tela, rode com Xvfb.

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## Construir, testar e rodar

```bash
cd blood
blood pkg fetch                              # baixa as dependências travadas em package.lock
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # no Linux a janela abre por padrão
```

No macOS sem `KITSARA_SHOW`, o app sobe só com o item na barra de menus: clique esquerdo abre e fecha a janela, clique direito abre "Open Kitsara" e "Quit Kitsara". No Linux a janela abre junto com o ícone de bandeja; fechar a janela a esconde e, sem bandeja disponível, o app encerra.

### Pacote para Debian e Ubuntu

```bash
cd blood
sudo scripts/install_wgpu.sh    # wgpu-native fixado, instalado em /usr/local
scripts/package_deb.sh          # gera dist/kitsara_0.1.0_amd64.deb
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

Gerado no Ubuntu 24.04, o pacote exige glibc 2.38 ou mais nova (Ubuntu 24.04+, Debian 13+).

O CI em `.github/workflows/blood.yml` também gera, instala e testa esse pacote. Ele roda `blood pkg fetch`, `blood check` e `blood test` no Linux a cada pull request e em `main`.

## Estrutura

- `blood/`: o app em Blood, com código (`.blood`), shims nativos (`platform/macos.m`, `platform/linux.c`, `platform/linux_tray.c`), o wrapper de Clang e os testes Blood.
- [`blood/README.md`](blood/README.md): módulos, plataformas, dados de configuração e o que ainda falta.
- [`GLOSSARY.md`](GLOSSARY.md): termos do domínio usados no código e na documentação.
- [`docs/adr/`](docs/adr/): decisões de arquitetura (app em Blood no repositório público, site no privado; sem licença, contribuição voluntária).

## Limites

- Cada chip expõe sensores diferentes. Quando um sensor não existe, o app mostra vazio em vez de inventar número.
- A lista de processos mostra o top 40 por CPU e o top 15 por memória, não o conjunto completo do sistema.
- O app só observa. Não altera frequência, voltagem nem velocidade de ventoinha.
- Blood é pré-alpha: a biblioteca de criptografia/TLS e o runtime não são auditados. `blood/package.lock` está fixado na 0.0.20.
- O Linux ainda não tem pacote para arm64, e o macOS ainda não tem bundle assinado nem notarizado. Detalhes em [`blood/README.md`](blood/README.md).

## Licença

O Kitsara é distribuído sob a [licença MIT](LICENSE). Copyright (c) 2026 Claudio Rocha Júnior.

## Apoio e contribuição

O Kitsara é gratuito e de código aberto sob MIT. Não há chave de licença, paywall nem modo lite, e todos os recursos ficam disponíveis sem pagar.

**Contribuições voluntárias.** As contribuições são feitas pelo site do Kitsara, que registra doações avulsas ou mensais pelo Stripe. O app usa `https://kitsara.app` por padrão; defina `KITSARA_SITE_URL` para apontar para outra origem. Depois de contribuir, abra Configurações, informe o mesmo e-mail, peça um código de seis dígitos e confirme para receber o selo de contribuidor. As contribuições não desbloqueiam recursos. O site e a integração de pagamento ficam em um repositório privado separado, como descreve o [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

**Suporte pago.** Uma pequena oferta de suporte pago opcional está em avaliação e ainda não está disponível. Hoje não existe plano de suporte pago, preço, checkout nem nível de suporte. O app continua gratuito e sem paywall.

**Código e issues.** Issues e pull requests são bem-vindas neste repositório. Rode `blood check` e `blood test` antes de enviar uma mudança. O CI em `.github/workflows/blood.yml` roda `blood pkg fetch`, `blood check` e `blood test` no Linux a cada pull request e em `main`, e também gera, instala e testa o pacote `.deb`.
