//! Database configuration tests

use iron_core::db::DbConfig;

#[test]
fn test_default_config() {
    let config = DbConfig::default();
    assert_eq!(config.max_connections, 100);
    assert_eq!(config.min_connections, 10);
    assert_eq!(config.connect_timeout, 30);
}

#[test]
fn test_config_validation_empty_url() {
    let config = DbConfig {
        url: String::new(),
        ..Default::default()
    };
    assert!(config.validate().is_err());
}

#[test]
fn test_config_validation_invalid_url() {
    let config = DbConfig {
        url: "mysql://localhost/db".to_string(),
        ..Default::default()
    };
    assert!(config.validate().is_err());
}

#[test]
fn test_config_validation_zero_max_connections() {
    let config = DbConfig {
        url: "postgres://localhost/test".to_string(),
        max_connections: 0,
        ..Default::default()
    };
    assert!(config.validate().is_err());
}

#[test]
fn test_config_validation_min_exceeds_max() {
    let config = DbConfig {
        url: "postgres://localhost/test".to_string(),
        max_connections: 5,
        min_connections: 10,
        ..Default::default()
    };
    assert!(config.validate().is_err());
}

#[test]
fn test_config_validation_valid_postgres() {
    let config = DbConfig {
        url: "postgres://user:pass@localhost:5432/db".to_string(),
        ..Default::default()
    };
    assert!(config.validate().is_ok());
}

#[test]
fn test_config_validation_valid_postgresql() {
    let config = DbConfig {
        url: "postgresql://user:pass@localhost:5432/db".to_string(),
        ..Default::default()
    };
    assert!(config.validate().is_ok());
}

#[test]
fn test_config_duration_conversions() {
    let config = DbConfig {
        url: "postgres://localhost/test".to_string(),
        connect_timeout: 10,
        idle_timeout: 60,
        max_lifetime: 300,
        ..Default::default()
    };

    assert_eq!(config.connect_timeout_duration().as_secs(), 10);
    assert_eq!(config.idle_timeout_duration().as_secs(), 60);
    assert_eq!(config.max_lifetime_duration().as_secs(), 300);
}

#[test]
fn test_config_from_env() {
    std::env::set_var("DATABASE_URL", "postgres://test:test@localhost/testdb");
    std::env::set_var("DB_MAX_CONNECTIONS", "20");
    std::env::set_var("DB_MIN_CONNECTIONS", "5");

    let config = DbConfig::from_env().expect("Failed to create config from env");

    assert_eq!(config.url, "postgres://test:test@localhost/testdb");
    assert_eq!(config.max_connections, 20);
    assert_eq!(config.min_connections, 5);

    // Cleanup
    std::env::remove_var("DATABASE_URL");
    std::env::remove_var("DB_MAX_CONNECTIONS");
    std::env::remove_var("DB_MIN_CONNECTIONS");
}

#[test]
fn test_config_from_env_defaults() {
    std::env::set_var("DATABASE_URL", "postgres://localhost/test");

    let config = DbConfig::from_env().expect("Failed to create config from env");

    assert_eq!(config.max_connections, 100); // default
    assert_eq!(config.min_connections, 10); // default
    assert_eq!(config.connect_timeout, 30); // default

    std::env::remove_var("DATABASE_URL");
}

#[test]
fn test_config_serialization() {
    let config = DbConfig {
        url: "postgres://localhost/test".to_string(),
        max_connections: 50,
        min_connections: 5,
        connect_timeout: 20,
        idle_timeout: 300,
        max_lifetime: 600,
        log_statements: true,
    };

    let json = serde_json::to_string(&config).expect("Failed to serialize");
    let deserialized: DbConfig = serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(config.url, deserialized.url);
    assert_eq!(config.max_connections, deserialized.max_connections);
    assert_eq!(config.log_statements, deserialized.log_statements);
}
