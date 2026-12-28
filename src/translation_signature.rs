//! Verifies Mozilla Remote Settings content signatures.
//!
//! This module performs no network access and never writes to the model store.
//! The caller must provide the exact canonical message, the signature mode,
//! the URL-safe Base64 signature, and the bounded PEM certificate chain.
use base64::{engine::general_purpose::URL_SAFE, Engine as _};
use openssl::{
    bn::BigNum,
    ecdsa::EcdsaSig,
    hash::{hash, MessageDigest},
    pkey::Id,
    sign::Verifier,
    stack::Stack,
    x509::{store::X509StoreBuilder, X509, X509PurposeRef, X509StoreContext},
};
use serde_json::Value;
use url::Url;

const ROOT_CERT_PEM: &[u8] =
    include_bytes!("../assets/translation/mozilla-content-signature-prod.pem");
const ROOT_SHA256: [u8; 32] = [
    0xC8, 0xA8, 0x0E, 0x9A, 0xFA, 0xEF, 0x4E, 0x21,
    0x9B, 0x6F, 0xB5, 0xD7, 0xA7, 0x1D, 0x0F, 0x10,
    0x12, 0x23, 0xBA, 0xC5, 0x00, 0x1A, 0xC2, 0x8F,
    0x9B, 0x0D, 0x43, 0xDC, 0x59, 0xA1, 0x06, 0xDB,
];
const EXPECTED_SIGNER: &str = "remote-settings.content-signature.mozilla.org";
const MAX_CHAIN_BYTES: usize = 64 * 1024;
const MAX_CHAIN_CERTIFICATES: usize = 8;
const MAX_MESSAGE_BYTES: usize = 16 * 1024 * 1024;
const RAW_P384_SIGNATURE_BYTES: usize = 96;
const CONTENT_SIGNATURE_PREFIX: &[u8] = b"Content-Signature:\0";


const MAX_X5U_BYTES: usize = 2048;
const MAX_SIGNATURE_CANDIDATES: usize = 8;
const CERTIFICATE_CDN_HOST: &str = "content-signature-2.cdn.mozilla.net";

/// One usable Gecko Remote Settings signature entry after metadata filtering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteSettingsSignatureCandidate {
    pub x5u: String,
    pub signature: String,
    pub mode: &'static str,
}

/// Extract usable P-384 signature entries from a collection metadata object.
///
/// Firefox ignores entries missing required fields or using an unsupported
/// mode, and tries each remaining signature in order. Kalsit additionally
/// restricts certificate-chain URLs to Mozilla's dedicated HTTPS CDN because
/// it is a native application and must not turn signed metadata into an
/// arbitrary URL fetch primitive.
pub fn signature_candidates(
    metadata: &Value,
) -> Result<Vec<RemoteSettingsSignatureCandidate>, String> {
    let signatures = metadata
        .get("signatures")
        .and_then(Value::as_array)
        .filter(|entries| !entries.is_empty())
        .ok_or_else(|| "Remote Settings no contiene firmas utilizables".to_string())?;

    if signatures.len() > MAX_SIGNATURE_CANDIDATES {
        return Err("Remote Settings excede el máximo de firmas permitidas".into());
    }

    let mut candidates = Vec::new();
    for entry in signatures {
        let Some(object) = entry.as_object() else { continue };
        let (Some(x5u), Some(signature)) = (
            object.get("x5u").and_then(Value::as_str),
            object.get("signature").and_then(Value::as_str),
        ) else {
            continue;
        };
        if x5u.len() > MAX_X5U_BYTES || !is_allowed_certificate_url(x5u) {
            continue;
        }
        if signature.is_empty()
            || signature.len() > 256
            || !signature.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'=')
            })
        {
            continue;
        }
        let mode = match object.get("mode") {
            None | Some(Value::Null) => "p384ecdsa",
            Some(Value::String(mode)) if mode == "p384ecdsa" => "p384ecdsa",
            _ => continue,
        };
        let decoded = match URL_SAFE.decode(signature) {
            Ok(decoded) if decoded.len() == RAW_P384_SIGNATURE_BYTES => decoded,
            _ => continue,
        };
        let _ = decoded;
        candidates.push(RemoteSettingsSignatureCandidate {
            x5u: x5u.to_string(),
            signature: signature.to_string(),
            mode,
        });
    }
    if candidates.is_empty() {
        return Err("Remote Settings no contiene firmas P-384 válidas para Kalsit".into());
    }
    Ok(candidates)
}

/// Permit only direct HTTPS certificate-chain URLs on Mozilla's signing CDN.
/// The HTTP client must still disable redirects and enforce response size and
/// content-type limits; this check is not a replacement for those controls.
pub fn is_allowed_certificate_url(value: &str) -> bool {
    let Ok(url) = Url::parse(value) else { return false };
    if url.scheme() != "https"
        || url.host_str() != Some(CERTIFICATE_CDN_HOST)
        || url.port_or_known_default() != Some(443)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return false;
    }
    let path = url.path();
    let valid_prefix = path.starts_with("/g/chains/") || path.starts_with("/chains/");
    valid_prefix
        && path.ends_with(".chain")
        && path.split('/').all(|segment| {
            segment.is_empty()
                || segment.bytes().all(|byte| {
                    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                })
        })
        && !path.split('/').any(|segment| segment == "." || segment == "..")
}

/// Verify one Gecko Remote Settings content signature.
///
/// `canonical_json` must contain the exact canonical JSON without a prefix.
/// This function adds Gecko's `Content-Signature:\0` prefix itself. The
/// signature is the URL-safe Base64 raw
/// ECDSA P-384 `r || s` value used by Mozilla's content-signature protocol.
///
/// The certificate chain is validated only against Kalsit's pinned Mozilla
/// production root. System CA roots are deliberately not consulted.
pub fn verify_remote_settings_signature(
    mode: &str,
    signature_base64: &str,
    certificate_chain_pem: &[u8],
    canonical_json: &[u8],
) -> Result<(), String> {
    if mode != "p384ecdsa" {
        return Err("Algoritmo de firma Remote Settings no admitido".into());
    }
    if signature_base64.is_empty() || signature_base64.len() > 256 {
        return Err("Firma vacía o demasiado grande".into());
    }
    if certificate_chain_pem.is_empty() || certificate_chain_pem.len() > MAX_CHAIN_BYTES {
        return Err("Cadena de certificados vacía o demasiado grande".into());
    }
    if canonical_json.is_empty()
        || canonical_json.len() > MAX_MESSAGE_BYTES - CONTENT_SIGNATURE_PREFIX.len()
    {
        return Err("JSON canónico vacío o demasiado grande".into());
    }
    let mut signed_message = Vec::with_capacity(CONTENT_SIGNATURE_PREFIX.len() + canonical_json.len());
    signed_message.extend_from_slice(CONTENT_SIGNATURE_PREFIX);
    signed_message.extend_from_slice(canonical_json);

    let root = pinned_root()?;
    let certificates = X509::stack_from_pem(certificate_chain_pem)
        .map_err(|e| format!("Cadena PEM inválida: {e}"))?;
    if certificates.is_empty() || certificates.len() > MAX_CHAIN_CERTIFICATES {
        return Err("Cantidad de certificados fuera de límites".into());
    }

    // Gecko expects the end-entity certificate first. Any copy of the pinned
    // root in the supplied chain is ignored; trust comes only from our bundle.
    let leaf = certificates[0].to_owned();
    let mut intermediates = Stack::new()
        .map_err(|e| format!("No se pudo crear la cadena intermedia: {e}"))?;
    let root_der = root
        .to_der()
        .map_err(|e| format!("Certificado raíz inválido: {e}"))?;
    for certificate in certificates.iter().skip(1) {
        let der = certificate
            .to_der()
            .map_err(|e| format!("Certificado intermedio inválido: {e}"))?;
        if der != root_der {
            intermediates
                .push(certificate.to_owned())
                .map_err(|e| format!("No se pudo añadir certificado intermedio: {e}"))?;
        }
    }

    require_expected_dns_san(&leaf)?;
    let public_key = leaf
        .public_key()
        .map_err(|e| format!("Clave pública del firmante inválida: {e}"))?;
    if public_key.id() != Id::EC {
        return Err("El certificado firmante no usa una clave EC".into());
    }
    let ec_key = public_key
        .ec_key()
        .map_err(|e| format!("Clave EC del firmante inválida: {e}"))?;
    ec_key
        .check_key()
        .map_err(|e| format!("Punto de clave EC inválido: {e}"))?;
    if ec_key.group().curve_name() != Some(openssl::nid::Nid::SECP384R1) {
        return Err("El certificado firmante no usa la curva P-384".into());
    }

    // OpenSSL 3.2+ exposes the dedicated code-signing purpose as "codesign".
    // Fail closed if the linked crypto library does not provide it.
    let purpose_index = X509PurposeRef::get_by_sname("codesign")
        .map_err(|_| "OpenSSL no ofrece validación de certificados code-signing (se requiere OpenSSL 3.2+)".to_string())?;
    let purpose = X509PurposeRef::from_idx(purpose_index)
        .map_err(|e| format!("Propósito code-signing no disponible: {e}"))?
        .purpose();

    let mut store_builder = X509StoreBuilder::new()
        .map_err(|e| format!("No se pudo crear el almacén de confianza: {e}"))?;
    store_builder
        .add_cert(root)
        .map_err(|e| format!("No se pudo fijar la raíz Mozilla: {e}"))?;
    store_builder
        .set_purpose(purpose)
        .map_err(|e| format!("No se pudo establecer el propósito code-signing: {e}"))?;
    let store = store_builder.build();

    let mut context = X509StoreContext::new()
        .map_err(|e| format!("No se pudo crear el verificador X.509: {e}"))?;
    let (chain_valid, chain_error) = context
        .init(&store, &leaf, &intermediates, |ctx| {
            let valid = ctx.verify_cert()?;
            Ok((valid, ctx.error()))
        })
        .map_err(|e| format!("No se pudo ejecutar la validación X.509: {e}"))?;
    if !chain_valid {
        return Err(format!("Cadena de certificados Mozilla no válida: {chain_error}"));
    }

    let raw_signature = URL_SAFE
        .decode(signature_base64)
        .map_err(|e| format!("Firma Base64 URL inválida: {e}"))?;
    if raw_signature.len() != RAW_P384_SIGNATURE_BYTES {
        return Err("La firma P-384 debe contener exactamente 96 bytes".into());
    }
    let r = BigNum::from_slice(&raw_signature[..48])
        .map_err(|e| format!("Componente r de la firma inválido: {e}"))?;
    let s = BigNum::from_slice(&raw_signature[48..])
        .map_err(|e| format!("Componente s de la firma inválido: {e}"))?;
    let der_signature = EcdsaSig::from_private_components(r, s)
        .and_then(|sig| sig.to_der())
        .map_err(|e| format!("No se pudo convertir la firma P-384: {e}"))?;

    let mut verifier = Verifier::new(MessageDigest::sha384(), &public_key)
        .map_err(|e| format!("No se pudo inicializar ECDSA/SHA-384: {e}"))?;
    verifier
        .update(&signed_message)
        .map_err(|e| format!("No se pudo procesar el mensaje firmado: {e}"))?;
    if !verifier
        .verify(&der_signature)
        .map_err(|e| format!("Error al verificar ECDSA: {e}"))?
    {
        return Err("La firma de Remote Settings no coincide con el contenido".into());
    }

    Ok(())
}

fn pinned_root() -> Result<X509, String> {
    let root = X509::from_pem(ROOT_CERT_PEM)
        .map_err(|e| format!("Certificado raíz Mozilla incluido inválido: {e}"))?;
    let der = root
        .to_der()
        .map_err(|e| format!("No se pudo codificar la raíz Mozilla: {e}"))?;
    let digest = hash(MessageDigest::sha256(), &der)
        .map_err(|e| format!("No se pudo calcular la huella de la raíz: {e}"))?;
    if digest.as_ref() != ROOT_SHA256.as_slice() {
        return Err("La huella del certificado raíz Mozilla no coincide".into());
    }
    Ok(root)
}

fn require_expected_dns_san(leaf: &X509) -> Result<(), String> {
    let names = leaf
        .subject_alt_names()
        .ok_or_else(|| "El certificado firmante no contiene Subject Alternative Name".to_string())?;
    let matches = names.iter().any(|name| {
        name.dnsname()
            .is_some_and(|dns| dns.eq_ignore_ascii_case(EXPECTED_SIGNER))
    });
    if !matches {
        return Err("El SAN DNS del certificado no coincide con el firmante Remote Settings".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_direct_mozilla_certificate_cdn_urls() {
        assert!(is_allowed_certificate_url(
            "https://content-signature-2.cdn.mozilla.net/g/chains/202402/remote-settings.content-signature.mozilla.org-2026-12-14-18-01-22.chain"
        ));
        assert!(is_allowed_certificate_url(
            "https://content-signature-2.cdn.mozilla.net/chains/remote-settings.content-signature.mozilla.org-2022-03-01-08-35-12.chain"
        ));
        assert!(!is_allowed_certificate_url(
            "http://content-signature-2.cdn.mozilla.net/g/chains/test.chain"
        ));
        assert!(!is_allowed_certificate_url(
            "https://attacker.example/g/chains/test.chain"
        ));
        assert!(!is_allowed_certificate_url(
            "https://content-signature-2.cdn.mozilla.net.evil.example/g/chains/test.chain"
        ));
        assert!(!is_allowed_certificate_url(
            "https://content-signature-2.cdn.mozilla.net/g/chains/../test.chain"
        ));
        assert!(!is_allowed_certificate_url(
            "https://content-signature-2.cdn.mozilla.net/g/chains/test.chain?redirect=https://evil.example"
        ));
    }

    #[test]
    fn extracts_supported_signature_entries_and_skips_unsupported_ones() {
        let valid_signature = "A".repeat(128);
        let metadata = serde_json::json!({
            "signatures": [
                {"x5u":"https://attacker.example/g/chains/test.chain","signature":valid_signature,"mode":"p384ecdsa"},
                {"x5u":"https://content-signature-2.cdn.mozilla.net/g/chains/test.chain","signature":"bad","mode":"p384ecdsa"},
                {"x5u":"https://content-signature-2.cdn.mozilla.net/g/chains/test.chain","signature":valid_signature,"mode":"rsa"},
                {"x5u":"https://content-signature-2.cdn.mozilla.net/g/chains/test.chain","signature":valid_signature}
            ]
        });
        let candidates = signature_candidates(&metadata).unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].mode, "p384ecdsa");
        assert_eq!(candidates[0].signature, valid_signature);
    }

    #[test]
    fn rejects_metadata_without_usable_signatures() {
        assert!(signature_candidates(&serde_json::json!({})).is_err());
        assert!(signature_candidates(&serde_json::json!({"signatures":[]})).is_err());
    }

    #[test]
    fn pinned_root_has_expected_fingerprint() {
        assert!(pinned_root().is_ok());
    }

    #[test]
    fn rejects_unknown_signature_mode_before_parsing_chain() {
        let result = verify_remote_settings_signature("rsa", "bad", b"bad", b"message");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Algoritmo"));
    }

    #[test]
    fn rejects_oversized_certificate_chain_before_parsing() {
        let chain = vec![b' '; MAX_CHAIN_BYTES + 1];
        let result = verify_remote_settings_signature("p384ecdsa", "bad", &chain, b"message");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("demasiado grande"));
    }
}
