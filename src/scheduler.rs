//! Background scheduler for memory consolidation and maintenance

use crate::db::brain::Brain;
use crate::config_file::UserConfig;
use std::sync::Arc;
use tokio::sync::{Mutex, watch};
use tokio::time::{interval, Duration};
use tracing::{info, warn};

pub struct Scheduler {
    brain: Arc<Brain>,
    running: Arc<Mutex<bool>>,
    user_config: Arc<tokio::sync::RwLock<UserConfig>>,
    shutdown_tx: Arc<Mutex<Option<watch::Sender<()>>>>,
}

impl Scheduler {
    pub fn new(brain: Arc<Brain>, user_config: Arc<tokio::sync::RwLock<UserConfig>>) -> Self {
        Self {
            brain,
            running: Arc::new(Mutex::new(false)),
            user_config,
            shutdown_tx: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn start(&self) {
        let mut is_running = self.running.lock().await;
        if *is_running {
            warn!("Scheduler already running");
            return;
        }
        *is_running = true;
        drop(is_running);

        let brain = self.brain.clone();
        let running = self.running.clone();
        let user_config = self.user_config.clone();
        let shutdown_tx = self.shutdown_tx.clone();

        let (tx, mut rx) = watch::channel(());
        {
            let mut tx_guard = shutdown_tx.lock().await;
            *tx_guard = Some(tx);
        }

        tokio::spawn(async move {
            let user_cfg = user_config.read().await;
            let mut consolidation_interval_hours: i64 = user_cfg.consolidation_interval_hours.unwrap_or(6) as i64;
            drop(user_cfg);

            info!("📅 Scheduler started with interval: {} hours", consolidation_interval_hours);

            loop {
                let interval_duration = if consolidation_interval_hours > 0 {
                    Duration::from_secs(consolidation_interval_hours as u64 * 3600)
                } else {
                    Duration::from_secs(86400)
                };

                let mut ticker = interval(interval_duration);

                tokio::select! {
                    _ = ticker.tick() => {}
                    result = rx.changed() => {
                        if result.is_ok() {
                            let _ = rx.borrow();
                        }
                        info!("📅 Scheduler received shutdown signal");
                        break;
                    }
                }

                {
                    let is_running = running.lock().await;
                    if !*is_running {
                        break;
                    }
                }

                let user_cfg = user_config.read().await;
                consolidation_interval_hours = user_cfg.consolidation_interval_hours.unwrap_or(6) as i64;
                let decay_enabled = user_cfg.auto_decay_enabled.unwrap_or(true);
                let flush_enabled = user_cfg.auto_flush_enabled.unwrap_or(true);
                let threshold = user_cfg.min_importance_threshold.unwrap_or(0.1);
                let llm_configured = user_cfg.llm_model.is_some();
                drop(user_cfg);

                if consolidation_interval_hours <= 0 {
                    info!("📅 Scheduler: consolidation disabled, skipping");
                    continue;
                }

                info!("🔄 Running scheduled consolidation...");

                if llm_configured {
                    match brain.consolidate_memories_llm(100).await {
                        Ok((processed, updated)) => {
                            info!("   LLM consolidation: processed={}, updated={}", processed, updated);
                        }
                        Err(e) => {
                            warn!("   LLM consolidation failed: {}", e);
                        }
                    }
                }

                if decay_enabled {
                    match brain.apply_decay_formula().await {
                        Ok(count) => {
                            info!("   Decay applied to {} memories", count);
                        }
                        Err(e) => {
                            warn!("   Decay failed: {}", e);
                        }
                    }
                }

                if flush_enabled {
                    match brain.flush_low_importance(threshold).await {
                        Ok(count) => {
                            info!("   Flushed {} low-importance memories", count);
                        }
                        Err(e) => {
                            warn!("   Flush failed: {}", e);
                        }
                    }
                }
            }

            // Reset running flag on exit so scheduler can be restarted
            let mut is_running = running.lock().await;
            *is_running = false;
            drop(is_running);

            info!("📅 Scheduler stopped");
        });
    }

    pub async fn stop(&self) {
        let mut is_running = self.running.lock().await;
        *is_running = false;
        drop(is_running);

        let mut tx_guard = self.shutdown_tx.lock().await;
        if let Some(tx) = tx_guard.take() {
            let _ = tx.send(());
        }
    }
}
