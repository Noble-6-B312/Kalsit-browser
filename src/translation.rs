//! Engine-independent, bounded translation request types and validation.
//!
//! This module deliberately contains no model format, runtime, process protocol,
//! browser-vendor catalog, or inference implementation.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_TRANSLATION_BYTES: usize = 64 * 1024;
pub const MAX_PENDING_TRANSLATIONS: usize = 16;
pub const MAX_TRANSLATION_BATCH_ITEMS: usize = 100;
pub const MAX_TRANSLATION_BATCH_BYTES: usize = 48 * 1024;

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
            (2..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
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
        bytes = bytes
            .checked_add(item.text.len())
            .ok_or(TranslationError::InvalidBatch)?;
        if bytes > MAX_TRANSLATION_BATCH_BYTES {
            return Err(TranslationError::InvalidBatch);
        }
    }
    Ok(())
}

/// Bounds in-flight work and rejects late or duplicate completions.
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
    InvalidBatch,
}

impl std::fmt::Display for TranslationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLanguageTag(tag) => {
                write!(formatter, "Etiqueta de idioma no válida: {tag}")
            }
            Self::InvalidRequestId => write!(
                formatter,
                "El identificador de solicitud debe ser distinto de cero"
            ),
            Self::SameLanguage => write!(formatter, "El idioma de origen y destino son iguales"),
            Self::EmptyText => write!(formatter, "No hay texto para traducir"),
            Self::TextTooLarge { actual, limit } => write!(
                formatter,
                "El texto supera el límite ({actual} bytes; máximo {limit})"
            ),
            Self::NulByte => write!(formatter, "El texto contiene un byte NUL"),
            Self::DuplicateRequestId(id) => write!(
                formatter,
                "El identificador de solicitud {id} ya está en uso"
            ),
            Self::UnknownRequestId(id) => write!(
                formatter,
                "La respuesta {id} no corresponde a una solicitud pendiente"
            ),
            Self::QueueFull => write!(formatter, "La cola de traducción está llena"),
            Self::InvalidBatch => write!(formatter, "El lote de traducción no es válido"),
        }
    }
}

impl std::error::Error for TranslationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_language_tags_and_requests() {
        let request = TranslationRequest {
            request_id: 1,
            source_language: LanguageTag::parse("en").unwrap(),
            target_language: LanguageTag::parse("es").unwrap(),
            text: "Hello world".into(),
        };
        assert!(request.validate().is_ok());
        assert!(LanguageTag::parse("english").is_err());
    }

    #[test]
    fn bounds_and_tracks_pending_requests() {
        let mut session = TranslationSession::default();
        assert!(session.begin(1).is_ok());
        assert_eq!(session.pending_count(), 1);
        assert!(session.finish(1).is_ok());
        assert!(matches!(
            session.finish(1),
            Err(TranslationError::UnknownRequestId(1))
        ));
    }

    #[test]
    fn validates_batches_and_rejects_duplicate_ids() {
        let valid = vec![
            TranslationBatchItem {
                id: 1,
                text: "Hello".into(),
            },
            TranslationBatchItem {
                id: 2,
                text: "Goodbye".into(),
            },
        ];
        assert!(validate_translation_batch(&valid).is_ok());
        let duplicate = vec![
            TranslationBatchItem {
                id: 1,
                text: "Hello".into(),
            },
            TranslationBatchItem {
                id: 1,
                text: "Again".into(),
            },
        ];
        assert!(matches!(
            validate_translation_batch(&duplicate),
            Err(TranslationError::InvalidBatch)
        ));
    }
}
