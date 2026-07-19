use std::fmt;

/// Error returned by [`crate::Plugin`] handlers. Delivered to the host as a UTF-8 string
/// with the ABI error bit set.
#[derive(Debug, Clone)]
pub struct PluginError(String);

impl PluginError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PluginError {}

impl From<String> for PluginError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<&str> for PluginError {
    fn from(message: &str) -> Self {
        Self(message.to_owned())
    }
}

/// Error from a host service call.
///
/// Domain-level failures (missing entity, permission denied, …) are not errors at this
/// level — they are carried inside the response messages themselves (`success`,
/// `optional error`, `found` fields). A host-side implementation failure traps the whole
/// guest call instead of returning.
#[derive(Debug, Clone)]
pub enum HostError {
    /// The host response failed to decode as the expected message.
    Decode(String),
    /// The host returned an error payload (ABI bit 31). The current host never does this;
    /// handled defensively.
    Host(String),
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(e) => write!(f, "failed to decode host response: {e}"),
            Self::Host(e) => write!(f, "host error: {e}"),
        }
    }
}

impl std::error::Error for HostError {}
