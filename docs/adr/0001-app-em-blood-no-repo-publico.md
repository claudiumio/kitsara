# 0001 — App em Blood no repositório público; site no privado

- Status: aceita
- Data: 2026-12-26

## Contexto

O Kitsara era um app Tauri 2 em Rust/React em `claudiumio/kitsara-private`, junto com o site
(Astro + Cloudflare Worker) usado na época das licenças. A reescrita em Blood madurou o suficiente
para virar o app principal, e a decisão foi abrir o código do app sem abrir o site e os segredos.

## Decisão

- `claudiumio/kitsara` (público, MIT) guarda só o app: `blood/`, `README.md`, `GLOSSARY.md`,
  `docs/adr/` e o CI `.github/workflows/blood.yml` (`blood check` + `blood test` no Linux).
- `claudiumio/kitsara-private` guarda o site (`site/`), o Cloudflare Worker, o D1, os secrets do
  Stripe/Resend e o histórico do app Tauri 2, marcado como histórico e desatualizado de propósito.
- O app fala com o site por `contributor.blood`, usando a origem `KITSARA_SITE_URL` (padrão
  `https://kitsara.app`). Segredos de pagamento nunca entram no repositório público.

## Consequências

- Qualquer pessoa pode ler, testar e contribuir com o app; o CI do público prova o app a cada push.
- Mudanças no contrato do endpoint exigem mudança nos dois repositórios, documentadas em
  `docs/PROTOCOLO-CONTRIBUIDORES.md` (privado).
- Os jobs de CI e o pipeline de versão do privado que ainda compilam o app Tauri 2 seguem no
  privado como histórico; não são a distribuição atual.
