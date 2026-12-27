# 0002 — Sem licença; contribuição voluntária com selo

- Status: aceita
- Data: 2026-12-26

## Contexto

O app era vendido com licença anual (planos mensal US$10, anual US$60 e vitalícia US$350), com
chave offline `KITSARA1` assinada com Ed25519, login `KITSARA2` por código de e-mail, lease de 7
dias, limite de 2 máquinas por e-mail e modo lite que bloqueava o Storage sem licença.

Com o app open source e sem paywall, o modelo de licença deixou de fazer sentido.

## Decisão

- O app não verifica licença e não bloqueia nenhum recurso: sem modo lite nem código morto de
  licenciamento (`license.blood`, `licensing.blood`, `license_worker.blood` foram removidos).
- O site registra doações pelo Payment Link do Stripe (avulso ou mensal). É contribuidor ativo
  quem tem `status = 'active'` e, se mensal, `access_until` no futuro; avulso não vence.
- O app confirma a posse do e-mail com um código de 6 dígitos: `POST /api/contributor/request`
  responde `202` genérico (`{"ok": true}`) exista ou não o contribuidor, e
  `POST /api/contributor/verify` responde `200 {"contributor": true}` para código válido. O app
  grava `contributor: true` em `settings.json` e mostra o selo de contribuidor.
- Os endpoints de contribuidor ficam no site, no repositório privado, porque fazem parte do
  fluxo de pagamento.

## Consequências

- O D1 do site usa as tabelas `contributors` e `contributor_challenges`; tabelas de licença foram
  removidas.
- READMEs e docs do app não citam mais licença, `KITSARA1`/`KITSARA2` nem modo lite.
- Documentos de licenciamento do repositório privado ficam como histórico, desatualizados de
  propósito; o contrato atual está em `docs/PROTOCOLO-CONTRIBUIDORES.md`.
