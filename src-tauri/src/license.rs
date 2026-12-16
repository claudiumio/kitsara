//! Licenciamento offline do Kitsara.
//!
//! Uma licença é uma string `KITSARA1.<payload>.<assinatura>`: payload JSON e
//! assinatura Ed25519, ambos em base64url sem padding. O app embute apenas a
//! chave pública; emitir licenças exige a chave privada, que fica fora do repo.
//!
//! Política: licença vencida não bloqueia o app — ela deixa de valer para
//! atualizações e suporte. Ninguém fica com um app que "parou de abrir".

use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

/// Prefixo de versão do formato. Se o formato mudar, muda o prefixo.
pub const PREFIX: &str = "KITSARA1";

/// Chave pública Ed25519 do emissor (base64url, 32 bytes).
/// Trocar esta chave invalida todas as licenças já emitidas.
pub const PUBLIC_KEY_B64: &str = "RDm3f1iia74N18OLtIqJ8U5V4oWDc8POVBjbnTzNtuM";

/// Dados assinados dentro de cada licença.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
    /// Identificador curto da licença, usado no suporte.
    pub id: String,
    pub email: String,
    pub plan: String,
    /// Unix seconds.
    pub issued_at: u64,
    /// Unix seconds; `0` = vitalícia.
    pub expires_at: u64,
}

/// Situação da licença instalada.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Active,
    Expired,
    Invalid,
    None,
}

/// Resumo pronto para a interface.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub state: State,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub license_id: Option<String>,
    pub expires_at: Option<u64>,
    /// Dias restantes (arredonda para cima). `None` para vitalícia ou vencida.
    pub days_left: Option<i64>,
}

impl Status {
    fn empty(state: State) -> Self {
        Self {
            state,
            email: None,
            plan: None,
            license_id: None,
            expires_at: None,
            days_left: None,
        }
    }
}

/// Por que uma licença não foi aceita.
#[derive(Debug)]
pub enum VerifyError {
    /// Formato errado, base64 inválido ou JSON quebrado.
    Malformed,
    /// Assinatura não bate com a chave pública.
    BadSignature,
    /// Assinatura boa, mas fora da validade (payload devolvido para exibição).
    Expired(Payload),
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Chave pública embutida no app.
pub fn verifying_key() -> &'static VerifyingKey {
    static KEY: LazyLock<VerifyingKey> = LazyLock::new(|| {
        let bytes = URL_SAFE_NO_PAD
            .decode(PUBLIC_KEY_B64)
            .expect("PUBLIC_KEY_B64 não é base64url válido");
        let bytes: [u8; 32] = bytes
            .try_into()
            .expect("PUBLIC_KEY_B64 precisa ter 32 bytes");
        VerifyingKey::from_bytes(&bytes).expect("PUBLIC_KEY_B64 não é uma chave Ed25519 válida")
    });
    &KEY
}

/// Assina um payload e devolve a licença no formato final.
pub fn sign(key: &SigningKey, payload: &Payload) -> String {
    let bytes = serde_json::to_vec(payload).expect("payload de licença é serializável");
    let signature = key.sign(&bytes);
    format!(
        "{PREFIX}.{}.{}",
        URL_SAFE_NO_PAD.encode(&bytes),
        URL_SAFE_NO_PAD.encode(signature.to_bytes())
    )
}

/// Confere a licença contra a chave pública embutida, na hora atual.
pub fn verify(key: &str) -> Result<Payload, VerifyError> {
    verify_at(key, now())
}

pub fn verify_at(key: &str, at: u64) -> Result<Payload, VerifyError> {
    verify_with(verifying_key(), key, at)
}

/// Mesma conferência, com chave explícita (testes e ferramenta).
pub fn verify_with(verifying: &VerifyingKey, key: &str, at: u64) -> Result<Payload, VerifyError> {
    // Espaço e quebra de linha somem: colar do e-mail costuma quebrar a chave.
    let compact: String = key.chars().filter(|c| !c.is_whitespace()).collect();
    let mut parts = compact.split('.');
    let (Some(prefix), Some(payload_b64), Some(signature_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(VerifyError::Malformed);
    };
    if prefix != PREFIX {
        return Err(VerifyError::Malformed);
    }

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| VerifyError::Malformed)?;
    let signature_bytes = URL_SAFE_NO_PAD
        .decode(signature_b64)
        .map_err(|_| VerifyError::Malformed)?;
    let signature =
        Signature::from_slice(&signature_bytes).map_err(|_| VerifyError::Malformed)?;

    // Assinatura primeiro, JSON depois: nada é interpretado antes de ser autêntico.
    verifying
        .verify_strict(&payload_bytes, &signature)
        .map_err(|_| VerifyError::BadSignature)?;

    let payload: Payload =
        serde_json::from_slice(&payload_bytes).map_err(|_| VerifyError::Malformed)?;
    if payload.expires_at != 0 && at >= payload.expires_at {
        return Err(VerifyError::Expired(payload));
    }
    Ok(payload)
}

/// Resumo de um payload já autenticado.
pub fn status_for(payload: &Payload, at: u64) -> Status {
    let expired = payload.expires_at != 0 && at >= payload.expires_at;
    let days_left = if payload.expires_at == 0 || expired {
        None
    } else {
        Some(((payload.expires_at - at) as i64 + 86_399) / 86_400)
    };
    Status {
        state: if expired { State::Expired } else { State::Active },
        email: Some(payload.email.clone()),
        plan: Some(payload.plan.clone()),
        license_id: Some(payload.id.clone()),
        expires_at: (payload.expires_at != 0).then_some(payload.expires_at),
        days_left,
    }
}

/// Situação a partir do texto salvo no disco (`None` = nenhuma licença).
pub fn status_from_key(key: Option<&str>, at: u64) -> Status {
    status_from_key_with(verifying_key(), key, at)
}

pub fn status_from_key_with(verifying: &VerifyingKey, key: Option<&str>, at: u64) -> Status {
    match key {
        None => Status::empty(State::None),
        Some(raw) => match verify_with(verifying, raw, at) {
            Ok(payload) => status_for(&payload, at),
            Err(VerifyError::Expired(payload)) => status_for(&payload, at),
            Err(_) => Status::empty(State::Invalid),
        },
    }
}

/// Atalho para gates internos (ex.: liberar a checagem de atualização).
pub fn is_active(key: Option<&str>, at: u64) -> bool {
    status_from_key(key, at).state == State::Active
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SEED: [u8; 32] = [42u8; 32];
    const ISSUED: u64 = 1_700_000_000;
    const EXPIRES: u64 = ISSUED + 365 * 86_400;

    fn signing() -> SigningKey {
        SigningKey::from_bytes(&TEST_SEED)
    }

    fn sample(expires_at: u64) -> Payload {
        Payload {
            id: "abc123".into(),
            email: "cliente@exemplo.com".into(),
            plan: "pro".into(),
            issued_at: ISSUED,
            expires_at,
        }
    }

    #[test]
    fn valid_license_round_trips() {
        let key = sign(&signing(), &sample(EXPIRES));
        let parsed = verify_with(&signing().verifying_key(), &key, ISSUED + 10)
            .expect("licença válida deveria passar");
        assert_eq!(parsed, sample(EXPIRES));
    }

    #[test]
    fn whitespace_from_email_paste_is_ignored() {
        let key = sign(&signing(), &sample(EXPIRES));
        let wrapped = format!(" {}\n{}\n", &key[..40], &key[40..]);
        assert!(verify_with(&signing().verifying_key(), &wrapped, ISSUED).is_ok());
    }

    #[test]
    fn expired_license_reports_payload() {
        let key = sign(&signing(), &sample(EXPIRES));
        match verify_with(&signing().verifying_key(), &key, EXPIRES) {
            Err(VerifyError::Expired(payload)) => {
                assert_eq!(payload.email, "cliente@exemplo.com");
            }
            other => panic!("esperava Expired, veio {other:?}"),
        }
    }

    #[test]
    fn tampered_payload_is_rejected() {
        let key = sign(&signing(), &sample(EXPIRES));
        let mut parts: Vec<&str> = key.split('.').collect();
        let forged = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&sample(EXPIRES + 86_400)).unwrap());
        parts[1] = &forged;
        let forged_key = parts.join(".");
        assert!(matches!(
            verify_with(&signing().verifying_key(), &forged_key, ISSUED),
            Err(VerifyError::BadSignature)
        ));
    }

    #[test]
    fn license_signed_by_other_key_is_rejected() {
        let other = SigningKey::from_bytes(&[9u8; 32]);
        let key = sign(&other, &sample(EXPIRES));
        assert!(matches!(
            verify_with(&signing().verifying_key(), &key, ISSUED),
            Err(VerifyError::BadSignature)
        ));
    }

    #[test]
    fn malformed_input_is_rejected() {
        for bad in [
            "",
            "KITSARA1",
            "KITSARA1.abc",
            "TERMO2.abc.def",
            "KITSARA1.!!!.???",
            "KITSARA1.YWJj.ZGVmZw",
        ] {
            assert!(
                matches!(
                    verify_with(&signing().verifying_key(), bad, ISSUED),
                    Err(VerifyError::Malformed)
                ),
                "aceitou entrada inválida: {bad:?}"
            );
        }
    }

    #[test]
    fn lifetime_license_never_expires() {
        let key = sign(&signing(), &sample(0));
        let parsed = verify_with(&signing().verifying_key(), &key, u64::MAX / 2)
            .expect("licença vitalícia deveria passar");
        let status = status_for(&parsed, u64::MAX / 2);
        assert_eq!(status.state, State::Active);
        assert_eq!(status.expires_at, None);
    }

    #[test]
    fn status_maps_each_state() {
        let verifying = signing().verifying_key();
        let active = sign(&signing(), &sample(EXPIRES));
        let expired = sign(&signing(), &sample(ISSUED + 1));
        assert_eq!(status_from_key_with(&verifying, None, ISSUED).state, State::None);
        assert_eq!(
            status_from_key_with(&verifying, Some(&active), ISSUED).state,
            State::Active
        );
        assert_eq!(
            status_from_key_with(&verifying, Some(&expired), ISSUED + 5).state,
            State::Expired
        );
        assert_eq!(
            status_from_key_with(&verifying, Some("lixo"), ISSUED).state,
            State::Invalid
        );
    }

    #[test]
    fn days_left_rounds_up() {
        let status = status_for(&sample(ISSUED + 86_400), ISSUED + 1);
        assert_eq!(status.days_left, Some(1));
    }
}
