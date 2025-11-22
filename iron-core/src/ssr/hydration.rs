//! Hydration system for server-rendered content
//!
//! Provides serialization and deserialization of server state for
//! client-side hydration, with selective hydration for performance.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Result type for hydration operations
pub type HydrationResult<T> = Result<T, HydrationError>;

/// Hydration error types
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
pub enum HydrationError {
    /// Serialization failed
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Deserialization failed
    #[error("Deserialization error: {0}")]
    Deserialization(String),

    /// State not found
    #[error("State not found for key: {0}")]
    StateNotFound(String),

    /// Invalid state format
    #[error("Invalid state format: {0}")]
    InvalidFormat(String),

    /// Hydration mismatch (server/client state differs)
    #[error("Hydration mismatch: {0}")]
    Mismatch(String),
}

/// Hydration state container
///
/// Holds serialized state data that can be embedded in HTML
/// and rehydrated on the client side.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HydrationState {
    /// Map of state keys to serialized values
    states: HashMap<String, serde_json::Value>,
    /// Metadata about the hydration state
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<HydrationMetadata>,
}

/// Metadata for hydration state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HydrationMetadata {
    /// Server render timestamp
    pub timestamp: i64,
    /// State version for compatibility checking
    pub version: String,
    /// Whether state is partial (selective hydration)
    pub partial: bool,
}

impl HydrationState {
    /// Create new empty hydration state
    pub fn new() -> Self {
        Self::default()
    }

    /// Create with metadata
    pub fn with_metadata(metadata: HydrationMetadata) -> Self {
        Self {
            states: HashMap::new(),
            metadata: Some(metadata),
        }
    }

    /// Insert serializable state
    pub fn insert<T: Serialize>(
        &mut self,
        key: impl Into<String>,
        value: &T,
    ) -> HydrationResult<()> {
        let serialized = serde_json::to_value(value)
            .map_err(|e| HydrationError::Serialization(e.to_string()))?;

        self.states.insert(key.into(), serialized);
        Ok(())
    }

    /// Get and deserialize state
    pub fn get<T: for<'de> Deserialize<'de>>(
        &self,
        key: &str,
    ) -> HydrationResult<T> {
        let value = self
            .states
            .get(key)
            .ok_or_else(|| HydrationError::StateNotFound(key.to_string()))?;

        serde_json::from_value(value.clone())
            .map_err(|e| HydrationError::Deserialization(e.to_string()))
    }

    /// Check if state exists
    pub fn contains(&self, key: &str) -> bool {
        self.states.contains_key(key)
    }

    /// Remove state by key
    pub fn remove(&mut self, key: &str) -> Option<serde_json::Value> {
        self.states.remove(key)
    }

    /// Get all state keys
    pub fn keys(&self) -> Vec<String> {
        self.states.keys().cloned().collect()
    }

    /// Serialize to JSON string
    pub fn to_json(&self) -> HydrationResult<String> {
        serde_json::to_string(self)
            .map_err(|e| HydrationError::Serialization(e.to_string()))
    }

    /// Deserialize from JSON string
    pub fn from_json(json: &str) -> HydrationResult<Self> {
        serde_json::from_str(json)
            .map_err(|e| HydrationError::Deserialization(e.to_string()))
    }

    /// Serialize to base64-encoded JSON (for HTML embedding)
    pub fn to_base64(&self) -> HydrationResult<String> {
        let json = self.to_json()?;
        Ok(base64::Engine::encode(&base64::engine::general_purpose::STANDARD, json.as_bytes()))
    }

    /// Deserialize from base64-encoded JSON
    pub fn from_base64(encoded: &str) -> HydrationResult<Self> {
        let decoded = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded)
            .map_err(|e| HydrationError::Deserialization(e.to_string()))?;

        let json = String::from_utf8(decoded)
            .map_err(|e| HydrationError::Deserialization(e.to_string()))?;

        Self::from_json(&json)
    }

    /// Merge another hydration state into this one
    pub fn merge(&mut self, other: HydrationState) {
        self.states.extend(other.states);
    }

    /// Get metadata
    pub fn metadata(&self) -> Option<&HydrationMetadata> {
        self.metadata.as_ref()
    }
}

/// Hydration data for embedding in HTML
///
/// This is the structure embedded in the `<script>` tag in the HTML
/// for client-side hydration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HydrationData {
    /// The hydration state
    pub state: HydrationState,
    /// Selective hydration markers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub markers: Option<Vec<HydrationMarker>>,
}

/// Marker for selective hydration
///
/// Indicates which parts of the page should be hydrated on the client.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HydrationMarker {
    /// DOM element ID or selector
    pub selector: String,
    /// State key associated with this element
    pub state_key: String,
    /// Priority (higher = hydrate sooner)
    pub priority: u8,
}

impl HydrationData {
    /// Create new hydration data
    pub fn new(state: HydrationState) -> Self {
        Self {
            state,
            markers: None,
        }
    }

    /// Add selective hydration markers
    pub fn with_markers(mut self, markers: Vec<HydrationMarker>) -> Self {
        self.markers = Some(markers);
        self
    }

    /// Generate HTML script tag for embedding
    pub fn to_script_tag(&self) -> HydrationResult<String> {
        let json = serde_json::to_string(self)
            .map_err(|e| HydrationError::Serialization(e.to_string()))?;

        Ok(format!(
            r#"<script id="__IRON_HYDRATION__" type="application/json">{}</script>"#,
            json
        ))
    }

    /// Generate inline script for immediate hydration
    pub fn to_inline_script(&self) -> HydrationResult<String> {
        let json = serde_json::to_string(self)
            .map_err(|e| HydrationError::Serialization(e.to_string()))?;

        Ok(format!(
            r#"<script>window.__IRON_HYDRATION__ = {};</script>"#,
            json
        ))
    }
}

/// Builder for hydration state
pub struct HydrationBuilder {
    state: HydrationState,
    markers: Vec<HydrationMarker>,
}

impl HydrationBuilder {
    /// Create new builder
    pub fn new() -> Self {
        Self {
            state: HydrationState::new(),
            markers: Vec::new(),
        }
    }

    /// Add state
    pub fn add_state<T: Serialize>(
        mut self,
        key: impl Into<String>,
        value: &T,
    ) -> HydrationResult<Self> {
        self.state.insert(key, value)?;
        Ok(self)
    }

    /// Add selective hydration marker
    pub fn add_marker(
        mut self,
        selector: impl Into<String>,
        state_key: impl Into<String>,
        priority: u8,
    ) -> Self {
        self.markers.push(HydrationMarker {
            selector: selector.into(),
            state_key: state_key.into(),
            priority,
        });
        self
    }

    /// Set metadata
    pub fn with_metadata(mut self, metadata: HydrationMetadata) -> Self {
        self.state.metadata = Some(metadata);
        self
    }

    /// Build hydration data
    pub fn build(self) -> HydrationData {
        HydrationData {
            state: self.state,
            markers: if self.markers.is_empty() {
                None
            } else {
                Some(self.markers)
            },
        }
    }
}

impl Default for HydrationBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct TestData {
        id: i64,
        name: String,
    }

    #[test]
    fn test_hydration_state_insert_get() {
        let mut state = HydrationState::new();
        let data = TestData {
            id: 1,
            name: "test".to_string(),
        };

        state.insert("test_data", &data).unwrap();

        let retrieved: TestData = state.get("test_data").unwrap();
        assert_eq!(retrieved, data);
    }

    #[test]
    fn test_hydration_state_serialization() {
        let mut state = HydrationState::new();
        state.insert("key", &"value").unwrap();

        let json = state.to_json().unwrap();
        let deserialized = HydrationState::from_json(&json).unwrap();

        let value: String = deserialized.get("key").unwrap();
        assert_eq!(value, "value");
    }

    #[test]
    fn test_hydration_state_base64() {
        let mut state = HydrationState::new();
        state.insert("key", &42i64).unwrap();

        let encoded = state.to_base64().unwrap();
        let decoded = HydrationState::from_base64(&encoded).unwrap();

        let value: i64 = decoded.get("key").unwrap();
        assert_eq!(value, 42);
    }

    #[test]
    fn test_hydration_data_script_tag() {
        let mut state = HydrationState::new();
        state.insert("test", &"value").unwrap();

        let data = HydrationData::new(state);
        let script = data.to_script_tag().unwrap();

        assert!(script.contains(r#"<script id="__IRON_HYDRATION__""#));
        assert!(script.contains(r#"type="application/json""#));
    }

    #[test]
    fn test_hydration_builder() {
        let data = HydrationBuilder::new()
            .add_state("key1", &"value1")
            .unwrap()
            .add_state("key2", &42i64)
            .unwrap()
            .add_marker("#app", "key1", 1)
            .build();

        assert!(data.state.contains("key1"));
        assert!(data.state.contains("key2"));
        assert_eq!(data.markers.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_state_merge() {
        let mut state1 = HydrationState::new();
        state1.insert("key1", &"value1").unwrap();

        let mut state2 = HydrationState::new();
        state2.insert("key2", &"value2").unwrap();

        state1.merge(state2);

        assert!(state1.contains("key1"));
        assert!(state1.contains("key2"));
    }
}
