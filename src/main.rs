//! WiFi Sense Main Application
//! 
//! This is the main entry point for the WiFi Sense system, responsible for
//! initializing and starting the API server.

use log::{info, error};
use env_logger::Env;

use wifi_sense_api::{init_app_state, start_server};

#[tokio::main]
async fn main() {
    // Initialize logger
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    
    info!("Starting WiFi Sense system...");
    
    // Initialize application state
    let app_state = init_app_state();
    
    // Start API server on port 8000
    match start_server(app_state, 8000).await {
        Ok(_) => {
            info!("WiFi Sense API server started successfully");
        },
        Err(e) => {
            error!("Failed to start WiFi Sense API server: {:?}", e);
            std::process::exit(1);
        },
    }
}
