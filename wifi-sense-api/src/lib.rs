//! WiFi Sense API Module
//! 
//! This module provides REST API and WebSocket services for the WiFi Sense system,
//! allowing clients to interact with the system and receive real-time data.

use axum::{Router, routing::get, routing::post, Json, extract::State, serve};
use tokio::net::TcpListener;
// use axum_extra::ws::{WebSocketUpgrade, WebSocket, Message};
use tower_http::cors::{CorsLayer, Any};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use tokio::sync::broadcast;
use log::{info, warn, error};
use serde::{Serialize, Deserialize};

use wifi_sense_core::{WifiSignal, HumanPose, VitalSigns, PresenceData, WifiSenseError, WifiSenseResult, SignalProcessor, PoseEstimator, VitalSignsMonitor, PresenceDetector};
use wifi_sense_signal::{WifiSignalProcessor, SignalFusionProcessor};
use wifi_sense_model::{WifiPoseEstimator, WifiVitalSignsMonitor, WifiPresenceDetector};

/// Application state
#[derive(Clone)]
pub struct AppState {
    /// Signal processor
    signal_processor: Arc<Mutex<WifiSignalProcessor>>,
    /// Signal fusion processor
    fusion_processor: Arc<Mutex<SignalFusionProcessor>>,
    /// Pose estimator
    pose_estimator: Arc<Mutex<WifiPoseEstimator>>,
    /// Vital signs monitor
    vital_signs_monitor: Arc<Mutex<WifiVitalSignsMonitor>>,
    /// Presence detector
    presence_detector: Arc<Mutex<WifiPresenceDetector>>,
    /// Broadcast channel for WebSocket messages
    tx: broadcast::Sender<String>,
}

/// API response structure
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    /// Status code
    pub status: u16,
    /// Message
    pub message: String,
    /// Data
    pub data: Option<T>,
}

/// Initialize the application state
pub fn init_app_state() -> AppState {
    let (tx, _) = broadcast::channel(100);
    
    AppState {
        signal_processor: Arc::new(Mutex::new(WifiSignalProcessor::new(10))),
        fusion_processor: Arc::new(Mutex::new(SignalFusionProcessor::new(1))),
        pose_estimator: Arc::new(Mutex::new(WifiPoseEstimator::new(17))),
        vital_signs_monitor: Arc::new(Mutex::new(WifiVitalSignsMonitor::new(5))),
        presence_detector: Arc::new(Mutex::new(WifiPresenceDetector::new("room1".to_string(), 5))),
        tx,
    }
}

/// Create the API router
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health check endpoint
        .route("/health", get(health_check))
        
        // Signal processing endpoints
        .route("/api/signal", post(process_signal))
        .route("/api/features", get(get_features))
        
        // Pose estimation endpoint
        .route("/api/pose", get(estimate_pose))
        
        // Vital signs endpoint
        .route("/api/vital-signs", get(monitor_vital_signs))
        
        // Presence detection endpoint
        .route("/api/presence", get(detect_presence))
        
        // Add CORS layer
        .layer(CorsLayer::new().allow_origin(Any))
        
        // Add state
        .with_state(state)
}

/// Health check handler
#[axum::debug_handler]
async fn health_check() -> Json<ApiResponse<()>> {
    Json(ApiResponse {
        status: 200,
        message: "OK".to_string(),
        data: None,
    })
}

/// Process signal handler
#[axum::debug_handler]
async fn process_signal(State(state): State<AppState>, Json(signal): Json<WifiSignal>) -> Json<ApiResponse<()>> {
    match state.signal_processor.lock().unwrap().process_signal(&signal) {
        Ok(_) => {
            Json(ApiResponse {
                status: 200,
                message: "Signal processed successfully".to_string(),
                data: None,
            })
        },
        Err(e) => {
            error!("Error processing signal: {:?}", e);
            Json(ApiResponse {
                status: 500,
                message: format!("Error processing signal: {:?}", e),
                data: None,
            })
        },
    }
}

/// Get features handler
#[axum::debug_handler]
async fn get_features(State(state): State<AppState>) -> Json<ApiResponse<Vec<f32>>> {
    match state.signal_processor.lock().unwrap().get_features() {
        Ok(features) => {
            Json(ApiResponse {
                status: 200,
                message: "Features retrieved successfully".to_string(),
                data: Some(features),
            })
        },
        Err(e) => {
            error!("Error getting features: {:?}", e);
            Json(ApiResponse {
                status: 500,
                message: format!("Error getting features: {:?}", e),
                data: None,
            })
        },
    }
}

/// Estimate pose handler
#[axum::debug_handler]
async fn estimate_pose(State(state): State<AppState>) -> Json<ApiResponse<HumanPose>> {
    // Get features
    let features = match state.signal_processor.lock().unwrap().get_features() {
        Ok(f) => f,
        Err(e) => {
            error!("Error getting features: {:?}", e);
            return Json(ApiResponse {
                status: 500,
                message: format!("Error getting features: {:?}", e),
                data: None,
            });
        },
    };
    
    // Estimate pose
    match state.pose_estimator.lock().unwrap().estimate_pose(&features) {
        Ok(pose) => {
            Json(ApiResponse {
                status: 200,
                message: "Pose estimated successfully".to_string(),
                data: Some(pose),
            })
        },
        Err(e) => {
            error!("Error estimating pose: {:?}", e);
            Json(ApiResponse {
                status: 500,
                message: format!("Error estimating pose: {:?}", e),
                data: None,
            })
        },
    }
}

/// Monitor vital signs handler
#[axum::debug_handler]
async fn monitor_vital_signs(State(state): State<AppState>) -> Json<ApiResponse<VitalSigns>> {
    // Get features
    let features = match state.signal_processor.lock().unwrap().get_features() {
        Ok(f) => f,
        Err(e) => {
            error!("Error getting features: {:?}", e);
            return Json(ApiResponse {
                status: 500,
                message: format!("Error getting features: {:?}", e),
                data: None,
            });
        },
    };
    
    // Monitor vital signs
    match state.vital_signs_monitor.lock().unwrap().monitor_vital_signs(&features) {
        Ok(vital_signs) => {
            Json(ApiResponse {
                status: 200,
                message: "Vital signs monitored successfully".to_string(),
                data: Some(vital_signs),
            })
        },
        Err(e) => {
            error!("Error monitoring vital signs: {:?}", e);
            Json(ApiResponse {
                status: 500,
                message: format!("Error monitoring vital signs: {:?}", e),
                data: None,
            })
        },
    }
}

/// Detect presence handler
#[axum::debug_handler]
async fn detect_presence(State(state): State<AppState>) -> Json<ApiResponse<PresenceData>> {
    // Get features
    let features = match state.signal_processor.lock().unwrap().get_features() {
        Ok(f) => f,
        Err(e) => {
            error!("Error getting features: {:?}", e);
            return Json(ApiResponse {
                status: 500,
                message: format!("Error getting features: {:?}", e),
                data: None,
            });
        },
    };
    
    // Detect presence
    match state.presence_detector.lock().unwrap().detect_presence(&features) {
        Ok(presence) => {
            Json(ApiResponse {
                status: 200,
                message: "Presence detected successfully".to_string(),
                data: Some(presence),
            })
        },
        Err(e) => {
            error!("Error detecting presence: {:?}", e);
            Json(ApiResponse {
                status: 500,
                message: format!("Error detecting presence: {:?}", e),
                data: None,
            })
        },
    }
}



/// Start the API server
pub async fn start_server(state: AppState, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let router = create_router(state);
    
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await?;
    
    info!("Starting WiFi Sense API server on {}", addr);
    
    serve(listener, router.into_make_service())
        .await?;
    
    Ok(())
}
