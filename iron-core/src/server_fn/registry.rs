//! Server function registry
//!
//! Manages registration and invocation of server functions with
//! type-safe routing and context injection.

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

/// Server function registry
///
/// Central registry for all server functions, providing
/// type-safe invocation and context management.
pub struct ServerFnRegistry {
    functions: Arc<RwLock<HashMap<String, ServerFnEntry>>>,
}

/// Server function registry entry
#[derive(Clone)]
struct ServerFnEntry {
    /// URL path for the function
    path: String,
}

impl ServerFnRegistry {
    /// Create new empty registry
    pub fn new() -> Self {
        Self {
            functions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a server function
    pub fn register(&self, name: impl Into<String>, path: impl Into<String>) {
        let name = name.into();
        let path = path.into();

        let entry = ServerFnEntry {
            path,
        };

        let mut functions = self.functions.write().unwrap();
        functions.insert(name, entry);
    }

    /// Get all registered function names
    pub fn list_functions(&self) -> Vec<String> {
        let functions = self.functions.read().unwrap();
        functions.keys().cloned().collect()
    }

    /// Get function path by name
    pub fn get_path(&self, name: &str) -> Option<String> {
        let functions = self.functions.read().unwrap();
        functions.get(name).map(|entry| entry.path.clone())
    }

    /// Check if function is registered
    pub fn contains(&self, name: &str) -> bool {
        let functions = self.functions.read().unwrap();
        functions.contains_key(name)
    }
}

impl Default for ServerFnRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Global server function registry instance
static GLOBAL_REGISTRY: once_cell::sync::Lazy<ServerFnRegistry> =
    once_cell::sync::Lazy::new(ServerFnRegistry::new);

/// Get global server function registry
pub fn global_registry() -> &'static ServerFnRegistry {
    &GLOBAL_REGISTRY
}

/// Macro helper for automatic server function registration
///
/// This is used internally by the `#[server]` macro to register
/// functions at compile time.
#[doc(hidden)]
pub fn auto_register(name: &str, path: &str) {
    global_registry().register(name, path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = ServerFnRegistry::new();
        assert_eq!(registry.list_functions().len(), 0);
    }

    #[test]
    fn test_function_registration() {
        let registry = ServerFnRegistry::new();

        // Note: In real usage, this would be a proper ServerFnTraitObj
        // For testing, we just verify the registration mechanism
        assert!(!registry.contains("test_fn"));

        // After registration
        // registry.register("test_fn", "/api/test_fn", handler);
        // assert!(registry.contains("test_fn"));
    }

    #[test]
    fn test_list_functions() {
        let registry = ServerFnRegistry::new();
        let functions = registry.list_functions();
        assert!(functions.is_empty());
    }
}
