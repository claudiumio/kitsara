# Kitsara

Temperatura do computador na barra de menus, para macOS (Apple Silicon) e Linux. O nome vem da raposa fennec: as orelhas grandes funcionam como radiadores de calor.

Versão **0.1.0**. O app é escrito na linguagem **Blood**. Código, plataformas, dados e pendências estão em [`blood/README.md`](blood/README.md); termos do domínio em [`GLOSSARY.md`](GLOSSARY.md), decisões de arquitetura em [`docs/adr/`](docs/adr/), e a licença é [MIT](LICENSE).

## O que faz

- Mostra a temperatura na barra de menus, colorida pelo estado (normal, atenção, quente, crítico), com ícone da raposa e animação conforme a temperatura.
- Visão geral com temperatura geral, CPU, GPU, memória e consumo; painel de energia com clocks, ventoinhas, bateria e pressão de memória.
- Histórico de 3 minutos e temperatura por núcleo (eficiência, performance e Super Cores no macOS).
- Processos ordenados por CPU, memória ou nome; sensores com busca e filtro por grupo.
- Consumo por domínio de energia e frequências dos clusters.
- Aviso nativo quando a temperatura fica crítica, com silêncio de 5 minutos entre avisos.
- Storage com limpeza para a Lixeira, auditoria em `cleanup-log.jsonl` (500 últimas entradas) e limpeza automática semanal opcional.
- Sem licença, paywall nem modo lite; quem faz uma doação pelo site pode ativar o selo de contribuidor nas Configurações com o e-mail e um código de 6 dígitos enviado por e-mail.
- Configurações de aparência, cores térmicas, animações, layout do Overview, menu bar e contribuidor.

No Linux, os sensores vêm de `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc` e `/sys`.

## Requisitos

- **Blood 0.0.20** no `PATH` (`~/.blood/bin`)
- **Clang** (no Linux, use o wrapper de Clang do repositório via `BLOOD_CC`)
- **macOS em Apple Silicon** ou **Linux** com display X11 e `curl` (Xvfb em servidor)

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

No macOS sem `KITSARA_SHOW`, o app sobe só com o item na barra de menus: clique esquerdo abre e fecha a janela, clique direito abre "Open Kitsara" e "Quit Kitsara". No Linux a janela abre junto com o ícone de bandeja; fechar a janela a esconde e, sem bandeja disponível, encerra o app.

### Pacote para Debian e Ubuntu

```bash
sudo scripts/install_wgpu.sh    # wgpu-native fixado, em /usr/local
scripts/package_deb.sh          # gera dist/kitsara_0.1.0_amd64.deb
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

Gerado no Ubuntu 24.04, o pacote exige glibc 2.38 ou mais nova (Ubuntu 24.04+, Debian 13+).

O CI em `.github/workflows/blood.yml` também gera, instala e testa esse pacote. Além disso, roda `blood pkg fetch`, `blood check` e `blood test` no Linux a cada pull request e em `main`.

## Estrutura

- `blood/`: app em Blood — código (`.blood`), shims nativos (`platform/macos.m`, `platform/linux.c`, `platform/linux_tray.c`), wrapper de Clang e 105 testes.
- [`blood/README.md`](blood/README.md): módulos, plataformas, dados de configuração e o que ainda falta.
- [`GLOSSARY.md`](GLOSSARY.md): termos do domínio usados no código e na documentação.
- [`docs/adr/`](docs/adr/): decisões de arquitetura (app em Blood no repo público, site no privado; sem licença, contribuição voluntária).

## Limites

- Cada chip expõe sensores diferentes; quando um sensor não existe, o app mostra vazio em vez de inventar número.
- A lista de processos mostra o top 40 por CPU e o top 15 por memória, não o conjunto completo do sistema.
- O app só observa. Não altera frequência, voltagem nem ventoinha.
- Blood é pré-alpha: biblioteca de criptografia/TLS e runtime não são auditados. `blood/package.lock` está fixado na 0.0.20.
- No Linux ainda falta um pacote para arm64; no macOS falta o bundle assinado/notarizado. Detalhes em [`blood/README.md`](blood/README.md).
