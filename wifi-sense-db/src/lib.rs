//! WiFi Sense Database Module
//! 
//! This module handles data storage and persistence for the WiFi Sense system,
//! including database initialization, data insertion, and querying.

use sqlx::{SqlitePool, sqlite::SqliteConnection};
use tokio::sync::Mutex;
use std::sync::Arc;

use wifi_sense_core::{WifiSignal, HumanPose, VitalSigns, PresenceData, WifiSenseError, WifiSenseResult};

/// Database manager
pub struct DatabaseManager {
    /// Database pool
    pool: Arc<Mutex<SqlitePool>>,
}

impl DatabaseManager {
    /// Create a new database manager
    pub async fn new(db_path: &str) -> WifiSenseResult<Self> {
        // Create database pool
        let pool = SqlitePool::connect(&format!("sqlite://{}", db_path)).await.map_err(|e| {
            WifiSenseError::Database(format!("Failed to connect to database: {:?}", e))
        })?;
        
        // Initialize database
        Self::init_database(&pool).await?;
        
        Ok(Self {
            pool: Arc::new(Mutex::new(pool)),
        })
    }
    
    /// Initialize database schema
    async fn init_database(pool: &SqlitePool) -> WifiSenseResult<()> {
        // Create signals table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS signals (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                rssi INTEGER NOT NULL,
                csi TEXT,
                channel INTEGER NOT NULL,
                mac_address TEXT NOT NULL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        "#).execute(pool).await.map_err(|e| {
            WifiSenseError::Database(format!("Failed to create signals table: {:?}", e))
        })?;
        
        // Create poses table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS poses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                person_id INTEGER NOT NULL,
                keypoints TEXT NOT NULL,
                confidence REAL NOT NULL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        "#).execute(pool).await.map_err(|e| {
            WifiSenseError::Database(format!("Failed to create poses table: {:?}", e))
        })?;
        
        // Create vital_signs table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS vital_signs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                person_id INTEGER NOT NULL,
                heart_rate REAL NOT NULL,
                respiration_rate REAL NOT NULL,
                confidence REAL NOT NULL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        "#).execute(pool).await.map_err(|e| {
            WifiSenseError::Database(format!("Failed to create vital_signs table: {:?}", e))
        })?;
        
        // Create presence table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS presence (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                room_id TEXT NOT NULL,
                person_count INTEGER NOT NULL,
                confidence REAL NOT NULL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
        "#).execute(pool).await.map_err(|e| {
            WifiSenseError::Database(format!("Failed to create presence table: {:?}", e))
        })?;
        
        Ok(())
    }
    
    /// Insert WiFi signal data
    pub async fn insert_signal(&self, signal: &WifiSignal) -> WifiSenseResult<()> {
        let csi_json = signal.csi.as_ref().map(|csi| {
            serde_json::to_string(csi).unwrap()
        });
        
        let pool = self.pool.lock().await;
        sqlx::query(r#"
            INSERT INTO signals (timestamp, rssi, csi, channel, mac_address)
            VALUES (?, ?, ?, ?, ?)
        "#).bind(signal.timestamp)
            .bind(signal.rssi)
            .bind(csi_json)
            .bind(signal.channel)
            .bind(&signal.mac_address)
            .execute(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to insert signal: {:?}", e))
            })?;
        
        Ok(())
    }
    
    /// Insert human pose data
    pub async fn insert_pose(&self, pose: &HumanPose) -> WifiSenseResult<()> {
        let keypoints_json = serde_json::to_string(&pose.keypoints).map_err(|e| {
            WifiSenseError::Database(format!("Failed to serialize keypoints: {:?}", e))
        })?;
        
        let pool = self.pool.lock().await;
        sqlx::query(r#"
            INSERT INTO poses (timestamp, person_id, keypoints, confidence)
            VALUES (?, ?, ?, ?)
        "#).bind(pose.timestamp)
            .bind(pose.person_id)
            .bind(&keypoints_json)
            .bind(pose.confidence)
            .execute(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to insert pose: {:?}", e))
            })?;
        
        Ok(())
    }
    
    /// Insert vital signs data
    pub async fn insert_vital_signs(&self, vital_signs: &VitalSigns) -> WifiSenseResult<()> {
        let pool = self.pool.lock().await;
        sqlx::query(r#"
            INSERT INTO vital_signs (timestamp, person_id, heart_rate, respiration_rate, confidence)
            VALUES (?, ?, ?, ?, ?)
        "#).bind(vital_signs.timestamp)
            .bind(vital_signs.person_id)
            .bind(vital_signs.heart_rate)
            .bind(vital_signs.respiration_rate)
            .bind(vital_signs.confidence)
            .execute(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to insert vital signs: {:?}", e))
            })?;
        
        Ok(())
    }
    
    /// Insert presence data
    pub async fn insert_presence(&self, presence: &PresenceData) -> WifiSenseResult<()> {
        let pool = self.pool.lock().await;
        sqlx::query(r#"
            INSERT INTO presence (timestamp, room_id, person_count, confidence)
            VALUES (?, ?, ?, ?)
        "#).bind(presence.timestamp)
            .bind(&presence.room_id)
            .bind(presence.person_count)
            .bind(presence.confidence)
            .execute(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to insert presence: {:?}", e))
            })?;
        
        Ok(())
    }
    
    /// Get recent signals
    pub async fn get_recent_signals(&self, limit: i32) -> WifiSenseResult<Vec<WifiSignal>> {
        let pool = self.pool.lock().await;
        let rows = sqlx::query(r#"
            SELECT timestamp, rssi, csi, channel, mac_address
            FROM signals
            ORDER BY timestamp DESC
            LIMIT ?
        "#).bind(limit)
            .fetch_all(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to get recent signals: {:?}", e))
            })?;
        
        let mut signals = Vec::new();
        for row in rows {
            let csi: Option<String> = row.try_get("csi").unwrap();
            let csi_data = csi.map(|s| {
                serde_json::from_str::<Vec<f32>>(&s).unwrap()
            });
            
            signals.push(WifiSignal {
                timestamp: row.try_get("timestamp").unwrap(),
                rssi: row.try_get("rssi").unwrap(),
                csi: csi_data,
                channel: row.try_get("channel").unwrap(),
                mac_address: row.try_get("mac_address").unwrap(),
            });
        }
        
        Ok(signals)
    }
    
    /// Get recent poses
    pub async fn get_recent_poses(&self, limit: i32) -> WifiSenseResult<Vec<HumanPose>> {
        let pool = self.pool.lock().await;
        let rows = sqlx::query(r#"
            SELECT timestamp, person_id, keypoints, confidence
            FROM poses
            ORDER BY timestamp DESC
            LIMIT ?
        "#).bind(limit)
            .fetch_all(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to get recent poses: {:?}", e))
            })?;
        
        let mut poses = Vec::new();
        for row in rows {
            let keypoints_json: String = row.try_get("keypoints").unwrap();
            let keypoints = serde_json::from_str(&keypoints_json).map_err(|e| {
                WifiSenseError::Database(format!("Failed to deserialize keypoints: {:?}", e))
            })?;
            
            poses.push(HumanPose {
                timestamp: row.try_get("timestamp").unwrap(),
                person_id: row.try_get("person_id").unwrap(),
                keypoints,
                confidence: row.try_get("confidence").unwrap(),
            });
        }
        
        Ok(poses)
    }
    
    /// Get recent vital signs
    pub async fn get_recent_vital_signs(&self, limit: i32) -> WifiSenseResult<Vec<VitalSigns>> {
        let pool = self.pool.lock().await;
        let rows = sqlx::query(r#"
            SELECT timestamp, person_id, heart_rate, respiration_rate, confidence
            FROM vital_signs
            ORDER BY timestamp DESC
            LIMIT ?
        "#).bind(limit)
            .fetch_all(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to get recent vital signs: {:?}", e))
            })?;
        
        let mut vital_signs_list = Vec::new();
        for row in rows {
            vital_signs_list.push(VitalSigns {
                timestamp: row.try_get("timestamp").unwrap(),
                person_id: row.try_get("person_id").unwrap(),
                heart_rate: row.try_get("heart_rate").unwrap(),
                respiration_rate: row.try_get("respiration_rate").unwrap(),
                confidence: row.try_get("confidence").unwrap(),
            });
        }
        
        Ok(vital_signs_list)
    }
    
    /// Get recent presence data
    pub async fn get_recent_presence(&self, limit: i32) -> WifiSenseResult<Vec<PresenceData>> {
        let pool = self.pool.lock().await;
        let rows = sqlx::query(r#"
            SELECT timestamp, room_id, person_count, confidence
            FROM presence
            ORDER BY timestamp DESC
            LIMIT ?
        "#).bind(limit)
            .fetch_all(&*pool).await.map_err(|e| {
                WifiSenseError::Database(format!("Failed to get recent presence: {:?}", e))
            })?;
        
        let mut presence_list = Vec::new();
        for row in rows {
            presence_list.push(PresenceData {
                timestamp: row.try_get("timestamp").unwrap(),
                room_id: row.try_get("room_id").unwrap(),
                person_count: row.try_get("person_count").unwrap(),
                confidence: row.try_get("confidence").unwrap(),
            });
        }
        
        Ok(presence_list)
    }
}
