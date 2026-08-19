use super::ContextualUserFragment;
use sha2::Digest;
use sha2::Sha256;

pub(crate) const BOOTSTRAP_IDENTITY_MAX_ENVELOPE_BYTES: usize = 8192;
const BOOTSTRAP_IDENTITY_OPEN: &str = "\n\n<blob-bootstrap-identity-v1>\n";
const BOOTSTRAP_IDENTITY_CLOSE: &str = "\n</blob-bootstrap-identity-v1>";
const BOOTSTRAP_IDENTITY_CLOSE_TAG: &str = "</blob-bootstrap-identity-v1>";

/// Opaque bootstrap identity admitted by core after all wire bounds are checked.
#[derive(Clone, PartialEq, Eq)]
pub struct BootstrapIdentityEnvelope {
    text: String,
    sha256: String,
}

impl std::fmt::Debug for BootstrapIdentityEnvelope {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BootstrapIdentityEnvelope")
            .field("byte_len", &self.text.len())
            .field("sha256", &self.sha256)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BootstrapIdentityEnvelopeError {
    Empty,
    TooLarge,
    ContainsNul,
    ContainsClosingMarker,
}

impl BootstrapIdentityEnvelope {
    pub(crate) fn try_new(text: String) -> Result<Self, BootstrapIdentityEnvelopeError> {
        if text.is_empty() {
            return Err(BootstrapIdentityEnvelopeError::Empty);
        }
        if text.len() > BOOTSTRAP_IDENTITY_MAX_ENVELOPE_BYTES {
            return Err(BootstrapIdentityEnvelopeError::TooLarge);
        }
        if text.contains('\0') {
            return Err(BootstrapIdentityEnvelopeError::ContainsNul);
        }
        if text.contains(BOOTSTRAP_IDENTITY_CLOSE_TAG) {
            return Err(BootstrapIdentityEnvelopeError::ContainsClosingMarker);
        }

        let sha256 = format!("{:x}", Sha256::digest(text.as_bytes()));
        Ok(Self { text, sha256 })
    }

    pub(crate) fn sha256(&self) -> &str {
        &self.sha256
    }

    pub(crate) fn render(&self) -> String {
        ContextualUserFragment::render(&BootstrapIdentityContext { envelope: self })
    }
}

struct BootstrapIdentityContext<'a> {
    envelope: &'a BootstrapIdentityEnvelope,
}

impl ContextualUserFragment for BootstrapIdentityContext<'_> {
    fn role(&self) -> &'static str {
        "developer"
    }

    fn markers(&self) -> (&'static str, &'static str) {
        Self::type_markers()
    }

    fn body(&self) -> String {
        self.envelope.text.clone()
    }

    fn type_markers() -> (&'static str, &'static str) {
        (BOOTSTRAP_IDENTITY_OPEN, BOOTSTRAP_IDENTITY_CLOSE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_admission_enforces_size_nul_and_closing_marker_laws() {
        assert_eq!(
            BootstrapIdentityEnvelope::try_new(String::new()),
            Err(BootstrapIdentityEnvelopeError::Empty)
        );
        assert_eq!(
            BootstrapIdentityEnvelope::try_new("x".repeat(8193)),
            Err(BootstrapIdentityEnvelopeError::TooLarge)
        );
        assert_eq!(
            BootstrapIdentityEnvelope::try_new("nul\0byte".to_string()),
            Err(BootstrapIdentityEnvelopeError::ContainsNul)
        );
        assert_eq!(
            BootstrapIdentityEnvelope::try_new(
                "escape </blob-bootstrap-identity-v1> wrapper".to_string()
            ),
            Err(BootstrapIdentityEnvelopeError::ContainsClosingMarker)
        );

        let admitted = BootstrapIdentityEnvelope::try_new("identity".to_string())
            .expect("valid bootstrap identity envelope");
        assert_eq!(
            admitted.render(),
            "\n\n<blob-bootstrap-identity-v1>\nidentity\n</blob-bootstrap-identity-v1>"
        );
        assert!(!format!("{admitted:?}").contains("identity"));
    }
}
