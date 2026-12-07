use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn};

/// Discord Rich Presence helper (Bloxstrap-style).
/// Gated behind settings: enabled + non-empty application_id.
pub struct DiscordPresence {
    application_id: String,
    enabled: bool,
    client: Option<DiscordIpcClient>,
    connected: bool,
}

impl DiscordPresence {
    pub fn new() -> Self {
        Self {
            application_id: String::new(),
            enabled: false,
            client: None,
            connected: false,
        }
    }

    /// Reconfigure from settings. Reconnects/disconnects as needed.
    pub fn configure(&mut self, enabled: bool, application_id: String) {
        let changed = self.enabled != enabled || self.application_id != application_id;
        self.enabled = enabled;
        self.application_id = application_id;

        if !self.enabled || self.application_id.is_empty() {
            self.disconnect();
            return;
        }

        if changed {
            self.disconnect();
            self.connect();
        } else if !self.connected {
            self.connect();
        }
    }

    fn connect(&mut self) {
        if self.application_id.is_empty() {
            return;
        }
        match DiscordIpcClient::new(&self.application_id) {
            Ok(mut client) => match client.connect() {
                Ok(()) => {
                    info!("Discord Rich Presence connected (app {})", self.application_id);
                    self.client = Some(client);
                    self.connected = true;
                }
                Err(e) => {
                    warn!("Discord Rich Presence connect failed: {}", e);
                    self.client = None;
                    self.connected = false;
                }
            },
            Err(e) => {
                warn!("Discord Rich Presence client create failed: {}", e);
            }
        }
    }

    pub fn disconnect(&mut self) {
        if let Some(mut client) = self.client.take() {
            let _ = client.close();
        }
        self.connected = false;
    }

    /// Update presence to reflect a running Roblox session.
    pub fn set_playing(&mut self, place_id: Option<u64>) {
        if !self.enabled || self.application_id.is_empty() {
            return;
        }
        if !self.connected {
            self.connect();
            if !self.connected {
                return;
            }
        }

        let details = match place_id {
            Some(id) if id > 0 => format!("Playing place {}", id),
            _ => "Playing Roblox".to_string(),
        };

        let activity_payload = activity::Activity::new()
            .state("In game")
            .details(&details)
            .assets(
                activity::Assets::new()
                    .large_image("roblox")
                    .large_text("Roblox"),
            );

        if let Some(client) = self.client.as_mut() {
            if let Err(e) = client.set_activity(activity_payload) {
                warn!("Discord set_activity failed: {}", e);
                self.disconnect();
            }
        }
    }

    /// Clear presence (no active game).
    pub fn clear(&mut self) {
        if !self.connected {
            return;
        }
        if let Some(client) = self.client.as_mut() {
            let _ = client.clear_activity();
        }
    }
}

impl Drop for DiscordPresence {
    fn drop(&mut self) {
        self.disconnect();
    }
}

// Global accessor
use std::sync::OnceLock;
static GLOBAL: OnceLock<Arc<Mutex<DiscordPresence>>> = OnceLock::new();

pub fn init_global() -> Arc<Mutex<DiscordPresence>> {
    let arc = Arc::new(Mutex::new(DiscordPresence::new()));
    let _ = GLOBAL.set(arc.clone());
    arc
}

pub fn global() -> Option<Arc<Mutex<DiscordPresence>>> {
    GLOBAL.get().cloned()
}

// Re-export for state type
pub type DiscordState = Arc<Mutex<DiscordPresence>>;