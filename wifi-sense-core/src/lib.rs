//! WiFi Sense Core Module
//! 
//! This module contains core types, traits, error definitions, and common interfaces
//! used across the WiFi Sense system.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Core error type for WiFi Sense system
#[derive(Error, Debug, Serialize, Deserialize)]
pub enum WifiSenseError {
    /// Error related to signal processing
    #[error("Signal processing error: {0}")]
    SignalProcessing(String),
    
    /// Error related to model inference
    #[error("Model inference error: {0}")]
    ModelInference(String),
    
    /// Error related to API operations
    #[error("API error: {0}")]
    Api(String),
    
    /// Error related to database operations
    #[error("Database error: {0}")]
    Database(String),
    
    /// Error related to hardware operations
    #[error("Hardware error: {0}")]
    Hardware(String),
    
    /// Error related to configuration
    #[error("Configuration error: {0}")]
    Configuration(String),
    
    /// Generic error
    #[error("Generic error: {0}")]
    Generic(String),
}

/// Result type for WiFi Sense operations
pub type WifiSenseResult<T> = Result<T, WifiSenseError>;

/// WiFi signal data type
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WifiSignal {
    /// Timestamp of the signal
    pub timestamp: u64,
    /// RSSI value
    pub rssi: i32,
    /// CSI data (if available)
    pub csi: Option<Vec<f32>>,
    /// Channel information
    pub channel: u8,
    /// MAC address of the device
    pub mac_address: String,
}

/// Human pose keypoint
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Keypoint {
    /// Keypoint ID (0-16 for 17-point model)
    pub id: u8,
    /// X coordinate
    pub x: f32,
    /// Y coordinate
    pub y: f32,
    /// Confidence score
    pub confidence: f32,
}

/// Human pose data
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HumanPose {
    /// Timestamp of the pose
    pub timestamp: u64,
    /// Person ID
    pub person_id: u32,
    /// List of keypoints
    pub keypoints: Vec<Keypoint>,
    /// Overall confidence score
    pub confidence: f32,
}

/// Vital signs data
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VitalSigns {
    /// Timestamp of the measurement
    pub timestamp: u64,
    /// Person ID
    pub person_id: u32,
    /// Heart rate (BPM)
    pub heart_rate: f32,
    /// Respiration rate (BPM)
    pub respiration_rate: f32,
    /// Confidence score
    pub confidence: f32,
}

/// Presence detection data
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PresenceData {
    /// Timestamp of the detection
    pub timestamp: u64,
    /// Room ID
    pub room_id: String,
    /// Number of people detected
    pub person_count: u32,
    /// Confidence score
    pub confidence: f32,
}

/// Device information
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DeviceInfo {
    /// Device ID
    pub device_id: String,
    /// Device type (e.g., ESP32-S3, Router)
    pub device_type: String,
    /// MAC address
    pub mac_address: String,
    /// Firmware version
    pub firmware_version: String,
    /// Battery level (if applicable)
    pub battery_level: Option<f32>,
}

/// System configuration
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SystemConfig {
    /// Server port
    pub server_port: u16,
    /// Database path
    pub database_path: String,
    /// Log level
    pub log_level: String,
    /// Maximum number of people to track
    pub max_person_count: u32,
    /// Update interval (ms)
    pub update_interval: u32,
}

/// Trait for signal processing
pub trait SignalProcessor {
    /// Process WiFi signal data
    fn process_signal(&mut self, signal: &WifiSignal) -> WifiSenseResult<()>;
    
    /// Get processed features
    fn get_features(&self) -> WifiSenseResult<Vec<f32>>;
}

/// Trait for pose estimation
pub trait PoseEstimator {
    /// Estimate human pose from features
    fn estimate_pose(&mut self, features: &[f32]) -> WifiSenseResult<HumanPose>;
}

/// Trait for vital signs monitoring
pub trait VitalSignsMonitor {
    /// Monitor vital signs from features
    fn monitor_vital_signs(&mut self, features: &[f32]) -> WifiSenseResult<VitalSigns>;
}

/// Trait for presence detection
pub trait PresenceDetector {
    /// Detect presence from features
    fn detect_presence(&mut self, features: &[f32]) -> WifiSenseResult<PresenceData>;
}
