//! Typed, bounded protocol for Kalsit's local translation worker.
//!
//! This module deliberately does not load models or perform inference. It
//! defines the Rust-side contract and request lifecycle shared by the browser
//! integration and the isolated Bergamot worker.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Maximum UTF-8 source text accepted in one request (64 KiB).
pub const MAX_TRANSLATION_BYTES: usize = 64 * 1024;
/// Prevent an unresponsive worker from accumulating an unbounded request queue.
pub const MAX_PENDING_TRANSLATIONS: usize = 16;
/// One DOM batch is kept below the Worker text limit with room for JSON overhead.
pub const MAX_TRANSLATION_BATCH_ITEMS: usize = 100;
pub const MAX_TRANSLATION_BATCH_BYTES: usize = 48 * 1024;

/// A validated BCP-47-like language tag used by the first translation milestone.
///
/// This intentionally accepts the simple language and language-region/script
/// forms needed by the initial catalog (for example `es`, `en`, `pt-BR`,
/// and `zh-Hans`). It is not intended to replace a complete BCP-47 registry.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LanguageTag(String);

impl LanguageTag {
    pub fn parse(value: impl Into<String>) -> Result<Self, TranslationError> {
        let value = value.into();
        let mut parts = value.split('-');
        let language = parts.next().unwrap_or_default();
        let valid_language = (2..=3).contains(&language.len())
            && language.bytes().all(|byte| byte.is_ascii_alphabetic());
        let valid_subtags = parts.all(|part| {
            (2..=8).contains(&part.len())
                && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
        });

        if !valid_language || !valid_subtags {
            return Err(TranslationError::InvalidLanguageTag(value));
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One text-only translation request. Page extraction and DOM mutation are
/// intentionally outside this first milestone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationRequest {
    pub request_id: u64,
    pub source_language: LanguageTag,
    pub target_language: LanguageTag,
    pub text: String,
}

impl TranslationRequest {
    pub fn validate(&self) -> Result<(), TranslationError> {
        if self.request_id == 0 {
            return Err(TranslationError::InvalidRequestId);
        }
        // Deserialization must not bypass language-tag validation.
        LanguageTag::parse(self.source_language.0.clone())?;
        LanguageTag::parse(self.target_language.0.clone())?;
        if self.source_language == self.target_language {
            return Err(TranslationError::SameLanguage);
        }
        if self.text.trim().is_empty() {
            return Err(TranslationError::EmptyText);
        }
        if self.text.len() > MAX_TRANSLATION_BYTES {
            return Err(TranslationError::TextTooLarge {
                actual: self.text.len(),
                limit: MAX_TRANSLATION_BYTES,
            });
        }
        if self.text.contains('\0') {
            return Err(TranslationError::NulByte);
        }
        Ok(())
    }
}

/// Native-side paths for one verified, locally stored translation engine payload.
/// URLs are restricted to Kalsit's internal asset namespace; binary data is fetched
/// directly by the worker instead of being serialized through JSON/base64.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationEnginePayload {
    #[serde(rename = "wasmUrl")]
    pub wasm_url: String,
    #[serde(rename = "translationModelPayloads")]
    pub translation_model_payloads: Vec<TranslationModelDescriptor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranslationModelDescriptor {
    pub source_language: String,
    pub target_language: String,
    pub language_model_files: TranslationModelFileUrls,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationModelFileUrls {
    pub model: String,
    pub lex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vocab: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub srcvocab: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trgvocab: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "qualityModel")]
    pub quality_model: Option<String>,
}

impl TranslationEnginePayload {
    pub fn validate(&self, source: &str, target: &str) -> Result<(), TranslationError> {
        validate_asset_path(&self.wasm_url)?;
        if self.translation_model_payloads.len() != 1 {
            return Err(TranslationError::InvalidEnginePayload);
        }
        let model = &self.translation_model_payloads[0];
        if model.source_language != source || model.target_language != target {
            return Err(TranslationError::InvalidEnginePayload);
        }
        let files = &model.language_model_files;
        if files.vocab.is_none() && (files.srcvocab.is_none() || files.trgvocab.is_none()) {
            return Err(TranslationError::InvalidEnginePayload);
        }
        for path in std::iter::once(&files.model)
            .chain(std::iter::once(&files.lex))
            .chain(files.vocab.iter())
            .chain(files.srcvocab.iter())
            .chain(files.trgvocab.iter())
            .chain(files.quality_model.iter())
        {
            validate_asset_path(path)?;
        }
        Ok(())
    }
}

fn validate_asset_path(path: &str) -> Result<(), TranslationError> {
    if !path.starts_with("/translation/")
        || path.chars().any(|ch| matches!(ch, '\\' | '?' | '#' | '%'))
        || path.split('/').any(|part| part == "." || part == "..")
    {
        return Err(TranslationError::InvalidEnginePayload);
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationBatchItem {
    pub id: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslatedBatchItem {
    pub id: u32,
    pub text: String,
}

pub fn validate_translation_batch(items: &[TranslationBatchItem]) -> Result<(), TranslationError> {
    if items.is_empty() || items.len() > MAX_TRANSLATION_BATCH_ITEMS {
        return Err(TranslationError::InvalidBatch);
    }
    let mut ids = HashSet::with_capacity(items.len());
    let mut bytes = 0usize;
    for item in items {
        if item.id == 0 || !ids.insert(item.id) || item.text.trim().is_empty() {
            return Err(TranslationError::InvalidBatch);
        }
        if item.text.contains('\0') {
            return Err(TranslationError::NulByte);
        }
        if item.text.len() > MAX_TRANSLATION_BATCH_BYTES {
            return Err(TranslationError::InvalidBatch);
        }
        bytes = bytes.checked_add(item.text.len()).ok_or(TranslationError::InvalidBatch)?;
        if bytes > MAX_TRANSLATION_BATCH_BYTES {
            return Err(TranslationError::InvalidBatch);
        }
    }
    Ok(())
}

/// Messages sent from Rust to the dedicated worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WorkerCommand {
    #[serde(rename = "initialize")]
    Initialize {
        #[serde(rename = "sourceLanguage")]
        source_language: String,
        #[serde(rename = "targetLanguage")]
        target_language: String,
        #[serde(rename = "enginePayload")]
        engine_payload: TranslationEnginePayload,
    },
    #[serde(rename = "translation-request")]
    TranslationRequest {
        #[serde(rename = "messageId")]
        message_id: u64,
        #[serde(rename = "sourceText")]
        source_text: String,
    },
    #[serde(rename = "translation-batch-request")]
    TranslationBatchRequest {
        #[serde(rename = "batchId")]
        batch_id: u64,
        items: Vec<TranslationBatchItem>,
    },
    #[serde(rename = "shutdown")]
    Shutdown,
}

/// Messages received from the dedicated worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WorkerEvent {
    #[serde(rename = "initialization-success")]
    InitializationSuccess,
    #[serde(rename = "initialization-error")]
    InitializationError { error: String },
    #[serde(rename = "translation-response")]
    TranslationResponse {
        #[serde(rename = "messageId")]
        message_id: u64,
        #[serde(rename = "targetText")]
        target_text: String,
        #[serde(rename = "inferenceMilliseconds")]
        inference_milliseconds: Option<f64>,
    },
    #[serde(rename = "translation-error")]
    TranslationError {
        #[serde(rename = "messageId")]
        message_id: u64,
        error: WorkerError,
    },
    #[serde(rename = "translation-batch-response")]
    TranslationBatchResponse {
        #[serde(rename = "batchId")]
        batch_id: u64,
        translations: Vec<TranslatedBatchItem>,
        #[serde(rename = "inferenceMilliseconds")]
        inference_milliseconds: Option<f64>,
    },
    #[serde(rename = "translation-batch-error")]
    TranslationBatchError {
        #[serde(rename = "batchId")]
        batch_id: u64,
        error: WorkerError,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerError {
    pub message: String,
}

/// Tracks requests currently owned by one worker instance. Responses for
/// unknown IDs are stale or malformed and must not be applied to a page.
#[derive(Debug, Default)]
pub struct TranslationSession {
    pending: HashSet<u64>,
}

impl TranslationSession {
    pub fn begin(&mut self, request_id: u64) -> Result<(), TranslationError> {
        if request_id == 0 {
            return Err(TranslationError::InvalidRequestId);
        }
        if self.pending.contains(&request_id) {
            return Err(TranslationError::DuplicateRequestId(request_id));
        }
        if self.pending.len() >= MAX_PENDING_TRANSLATIONS {
            return Err(TranslationError::QueueFull);
        }
        self.pending.insert(request_id);
        Ok(())
    }

    /// Completes a request only if it is still pending in this session.
    pub fn finish(&mut self, request_id: u64) -> Result<(), TranslationError> {
        if self.pending.remove(&request_id) {
            Ok(())
        } else {
            Err(TranslationError::UnknownRequestId(request_id))
        }
    }

    pub fn cancel_all(&mut self) {
        self.pending.clear();
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranslationError {
    InvalidLanguageTag(String),
    InvalidRequestId,
    SameLanguage,
    EmptyText,
    TextTooLarge { actual: usize, limit: usize },
    NulByte,
    DuplicateRequestId(u64),
    UnknownRequestId(u64),
    QueueFull,
    InvalidEnginePayload,
    InvalidBatch,
}

impl std::fmt::Display for TranslationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLanguageTag(tag) => write!(formatter, "Etiqueta de idioma no válida: {tag}"),
            Self::InvalidRequestId => write!(formatter, "El identificador de solicitud debe ser distinto de cero"),
            Self::SameLanguage => write!(formatter, "El idioma de origen y destino son iguales"),
            Self::EmptyText => write!(formatter, "No hay texto para traducir"),
            Self::TextTooLarge { actual, limit } => write!(formatter, "El texto supera el límite ({actual} bytes; máximo {limit})"),
            Self::NulByte => write!(formatter, "El texto contiene un byte NUL"),
            Self::DuplicateRequestId(id) => write!(formatter, "El identificador de solicitud {id} ya está en uso"),
            Self::UnknownRequestId(id) => write!(formatter, "La respuesta {id} no corresponde a una solicitud pendiente"),
            Self::QueueFull => write!(formatter, "La cola de traducción está llena"),
            Self::InvalidEnginePayload => write!(formatter, "El paquete local del motor de traducción no es válido"),
            Self::InvalidBatch => write!(formatter, "El lote de traducción no es válido"),
        }
    }
}

impl std::error::Error for TranslationError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(text: &str) -> TranslationRequest {
        TranslationRequest {
            request_id: 1,
            source_language: LanguageTag::parse("es").unwrap(),
            target_language: LanguageTag::parse("en").unwrap(),
            text: text.to_string(),
        }
    }

    #[test]
    fn accepts_initial_language_tags() {
        assert_eq!(LanguageTag::parse("es").unwrap().as_str(), "es");
        assert!(LanguageTag::parse("pt-BR").is_ok());
        assert!(LanguageTag::parse("zh-Hans").is_ok());
        assert!(LanguageTag::parse("english").is_err());
    }

    #[test]
    fn validates_text_request_limits() {
        assert!(request("Hola").validate().is_ok());
        let mut untrusted = request("Hola");
        untrusted.source_language = LanguageTag("not a tag".into());
        assert!(matches!(untrusted.validate(), Err(TranslationError::InvalidLanguageTag(_))));
        assert_eq!(request("  ").validate(), Err(TranslationError::EmptyText));
        assert_eq!(request("a\0b").validate(), Err(TranslationError::NulByte));
        assert!(matches!(
            request(&"x".repeat(MAX_TRANSLATION_BYTES + 1)).validate(),
            Err(TranslationError::TextTooLarge { .. })
        ));
    }

    #[test]
    fn rejects_duplicate_and_stale_worker_responses() {
        let mut session = TranslationSession::default();
        session.begin(7).unwrap();
        assert_eq!(session.begin(7), Err(TranslationError::DuplicateRequestId(7)));
        session.finish(7).unwrap();
        assert_eq!(session.finish(7), Err(TranslationError::UnknownRequestId(7)));
    }

    #[test]
    fn bounds_pending_requests_and_can_cancel_them() {
        let mut session = TranslationSession::default();
        for id in 1..=MAX_PENDING_TRANSLATIONS as u64 {
            session.begin(id).unwrap();
        }
        assert_eq!(session.begin(99), Err(TranslationError::QueueFull));
        session.cancel_all();
        assert_eq!(session.pending_count(), 0);
        session.begin(99).unwrap();
    }

    #[test]
    fn worker_error_events_match_the_javascript_protocol() {
        let initialization: WorkerEvent = serde_json::from_str(
            r#"{"type":"initialization-error","error":"Bergamot runtime missing"}"#
        )
        .unwrap();
        assert_eq!(
            initialization,
            WorkerEvent::InitializationError {
                error: "Bergamot runtime missing".into()
            }
        );

        let translation: WorkerEvent = serde_json::from_str(
            r#"{"type":"translation-error","messageId":9,"error":{"message":"Worker is not ready."}}"#
        )
        .unwrap();
        assert_eq!(
            translation,
            WorkerEvent::TranslationError {
                message_id: 9,
                error: WorkerError { message: "Worker is not ready.".into() }
            }
        );
    }

    #[test]
    fn engine_payload_only_accepts_internal_asset_paths() {
        let payload = TranslationEnginePayload {
            wasm_url: "/translation/bergamot-translator.wasm".into(),
            translation_model_payloads: vec![TranslationModelDescriptor {
                source_language: "es".into(),
                target_language: "en".into(),
                language_model_files: TranslationModelFileUrls {
                    model: "/translation/models/6573-656e/model".into(),
                    lex: "/translation/models/6573-656e/lex".into(),
                    vocab: Some("/translation/models/6573-656e/vocab".into()),
                    srcvocab: None,
                    trgvocab: None,
                    quality_model: None,
                },
            }],
        };
        assert!(payload.validate("es", "en").is_ok());
        assert!(payload.validate("en", "es").is_err());
        let mut unsafe_payload = payload;
        unsafe_payload.wasm_url = "https://example.invalid/engine.wasm".into();
        assert!(unsafe_payload.validate("es", "en").is_err());
    }

    #[test]
    fn initialize_command_serializes_asset_descriptors_without_binary_payloads() {
        let command = WorkerCommand::Initialize {
            source_language: "es".into(),
            target_language: "en".into(),
            engine_payload: TranslationEnginePayload {
                wasm_url: "/translation/bergamot-translator.wasm".into(),
                translation_model_payloads: vec![TranslationModelDescriptor {
                    source_language: "es".into(),
                    target_language: "en".into(),
                    language_model_files: TranslationModelFileUrls {
                        model: "/translation/models/6573-656e/model".into(),
                        lex: "/translation/models/6573-656e/lex".into(),
                        vocab: Some("/translation/models/6573-656e/vocab".into()),
                        srcvocab: None,
                        trgvocab: None,
                        quality_model: None,
                    },
                }],
            },
        };
        let json = serde_json::to_value(command).unwrap();
        assert_eq!(json["type"], "initialize");
        assert_eq!(json["enginePayload"]["wasmUrl"], "/translation/bergamot-translator.wasm");
        assert_eq!(json["enginePayload"]["translationModelPayloads"][0]["languageModelFiles"]["model"], "/translation/models/6573-656e/model");
    }

    #[test]
    fn validates_bounded_translation_batches() {
        let items = vec![
            TranslationBatchItem { id: 1, text: "Hola".into() },
            TranslationBatchItem { id: 2, text: "mundo".into() },
        ];
        assert!(validate_translation_batch(&items).is_ok());
        let duplicate = vec![items[0].clone(), items[0].clone()];
        assert_eq!(validate_translation_batch(&duplicate), Err(TranslationError::InvalidBatch));
        let huge = vec![TranslationBatchItem {
            id: 1, text: "x".repeat(MAX_TRANSLATION_BATCH_BYTES + 1),
        }];
        assert_eq!(validate_translation_batch(&huge), Err(TranslationError::InvalidBatch));
    }

    #[test]
    fn batch_protocol_uses_stable_json_field_names() {
        let command = WorkerCommand::TranslationBatchRequest {
            batch_id: 77,
            items: vec![TranslationBatchItem { id: 3, text: "Hola".into() }],
        };
        let json = serde_json::to_value(command).unwrap();
        assert_eq!(json["type"], "translation-batch-request");
        assert_eq!(json["batchId"], 77);
        assert_eq!(json["items"][0]["id"], 3);

        let event: WorkerEvent = serde_json::from_value(serde_json::json!({
            "type": "translation-batch-response",
            "batchId": 77,
            "translations": [{"id": 3, "text": "Hello"}],
            "inferenceMilliseconds": 2.0
        })).unwrap();
        assert_eq!(event, WorkerEvent::TranslationBatchResponse {
            batch_id: 77,
            translations: vec![TranslatedBatchItem { id: 3, text: "Hello".into() }],
            inference_milliseconds: Some(2.0),
        });
    }

    #[test]
    fn worker_messages_use_mozilla_compatible_names() {
        let command = WorkerCommand::TranslationRequest {
            message_id: 42,
            source_text: "Hola".into(),
        };
        let json = serde_json::to_value(command).unwrap();
        assert_eq!(json["type"], "translation-request");
        assert_eq!(json["messageId"], 42);
        assert_eq!(json["sourceText"], "Hola");

        let event = WorkerEvent::TranslationResponse {
            message_id: 42,
            target_text: "Hello".into(),
            inference_milliseconds: Some(2.5),
        };
        let json = serde_json::to_value(event).unwrap();
        assert_eq!(json["type"], "translation-response");
        assert_eq!(json["targetText"], "Hello");
    }
}
