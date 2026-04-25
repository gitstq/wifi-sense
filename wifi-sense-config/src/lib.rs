//! WiFi Sense Configuration Module
//! 
//! This module handles configuration management for the WiFi Sense system,
//! including loading, saving, and validating configuration settings.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use toml::Value;

use wifi_sense_core::{SystemConfig, WifiSenseError, WifiSenseResult};

/// Configuration manager
pub struct ConfigManager {
    /// Configuration file path
    config_path: String,
    /// Current configuration
    config: SystemConfig,
}

impl ConfigManager {
    /// Create a new configuration manager
    pub fn new(config_path: &str) -> WifiSenseResult<Self> {
        let config = Self::load_config(config_path)?;
        
        Ok(Self {
            config_path: config_path.to_string(),
            config,
        })
    }
    
    /// Load configuration from file
    pub fn load_config(config_path: &str) -> WifiSenseResult<SystemConfig> {
        let path = Path::new(config_path);
        
        if path.exists() {
            // Read configuration from file
            let mut file = File::open(path).map_err(|e| {
                WifiSenseError::Configuration(format!("Failed to open config file: {:?}", e))
            })?;
            
            let mut content = String::new();
            file.read_to_string(&mut content).map_err(|e| {
                WifiSenseError::Configuration(format!("Failed to read config file: {:?}", e))
            })?;
            
            // Parse configuration
            let config: SystemConfig = toml::from_str(&content).map_err(|e| {
                WifiSenseError::Configuration(format!("Failed to parse config file: {:?}", e))
            })?;
            
            Ok(config)
        } else {
            // Use default configuration
            let default_config = Self::default_config();
            
            // Save default configuration
            Self::save_config(config_path, &default_config)?;
            
            Ok(default_config)
        }
    }
    
    /// Save configuration to file
    pub fn save_config(config_path: &str, config: &SystemConfig) -> WifiSenseResult<()> {
        let content = toml::to_string_pretty(config).map_err(|e| {
            WifiSenseError::Configuration(format!("Failed to serialize config: {:?}", e))
        })?;
        
        let mut file = File::create(config_path).map_err(|e| {
            WifiSenseError::Configuration(format!("Failed to create config file: {:?}", e))
        })?;
        
        file.write_all(content.as_bytes()).map_err(|e| {
            WifiSenseError::Configuration(format!("Failed to write config file: {:?}", e))
        })?;
        
        Ok(())
    }
    
    /// Get default configuration
    pub fn default_config() -> SystemConfig {
        SystemConfig {
            server_port: 8000,
            database_path: "./wifi-sense.db".to_string(),
            log_level: "info".to_string(),
            max_person_count: 10,
            update_interval: 100,
        }
    }
    
    /// Get current configuration
    pub fn get_config(&self) -> &SystemConfig {
        &self.config
    }
    
    /// Update configuration
    pub fn update_config(&mut self, config: SystemConfig) -> WifiSenseResult<()> {
        self.config = config;
        Self::save_config(&self.config_path, &self.config)
    }
    
    /// Update specific configuration value
    pub fn update_value<T: Serialize>(&mut self, key: &str, value: T) -> WifiSenseResult<()> {
        // Convert current config to TOML
        let mut toml_value: Value = toml::to_value(&self.config).map_err(|e| {
            WifiSenseError::Configuration(format!("Failed to convert config to TOML: {:?}", e))
        })?;
        
        // Update value
        let keys: Vec<&str> = key.split('.').collect();
        Self::update_toml_value(&mut toml_value, &keys, value)?;
        
        // Convert back to SystemConfig
        self.config = toml::from_value(toml_value).map_err(|e| {
            WifiSenseError::Configuration(format!("Failed to convert TOML to config: {:?}", e))
        })?;
        
        // Save configuration
        Self::save_config(&self.config_path, &self.config)
    }
    
    /// Update TOML value recursively
    fn update_toml_value<T: Serialize>(toml_value: &mut Value, keys: &[&str], value: T) -> WifiSenseResult<()> {
        if keys.len() == 1 {
            *toml_value = toml::to_value(value).map_err(|e| {
                WifiSenseError::Configuration(format!("Failed to convert value to TOML: {:?}", e))
            })?;
        } else {
            let key = keys[0];
            let remaining_keys = &keys[1..];
            
            match toml_value {
                Value::Table(table) => {
                    if let Some(child) = table.get_mut(key) {
                        Self::update_toml_value(child, remaining_keys, value)?;
                    } else {
                        return Err(WifiSenseError::Configuration(
                            format!("Key '{}' not found in config", key)
                        ));
                    }
                },
                _ => {
                    return Err(WifiSenseError::Configuration(
                        format!("Key '{}' is not a table", key)
                    ));
                },
            }
        }
        
        Ok(())
    }
}
