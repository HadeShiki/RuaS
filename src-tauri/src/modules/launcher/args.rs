use crate::core::{AppError, Result};
use crate::modules::launcher::protocol::LaunchParams;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LaunchConfig {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub game_instance_id: Option<String>,
    pub is_play_together: bool,
    pub launch_data: Option<String>,
    pub custom_args: Vec<String>,
}

impl Default for LaunchConfig {
    fn default() -> Self {
        Self {
            place_id: 0,
            job_id: None,
            game_instance_id: None,
            is_play_together: false,
            launch_data: None,
            custom_args: Vec::new(),
        }
    }
}

impl LaunchConfig {
    pub fn from_params(params: LaunchParams) -> Self {
        Self {
            place_id: params.place_id,
            job_id: params.job_id,
            game_instance_id: params.game_instance_id,
            is_play_together: params.is_play_together,
            launch_data: params.launch_data,
            custom_args: params.custom_args,
        }
    }

    /// ลิงก์ `roblox://` ที่ส่งให้ OS/Roblox จัดการเอง
    /// ไม่มี credential อยู่ในลิงก์นี้ — Roblox จะเติม auth ticket จาก session ของผู้ใช้
    pub fn handoff_uri(&self) -> String {
        let mut query = url::form_urlencoded::Serializer::new(String::new());

        query.append_pair("placeId", &self.place_id.to_string());

        if let Some(job_id) = &self.job_id {
            query.append_pair("gameInstanceId", job_id);
        }

        if self.is_play_together {
            query.append_pair("isPlayTogetherGame", "true");
        }

        if let Some(launch_data) = &self.launch_data {
            query.append_pair("launchData", launch_data);
        }

        format!("roblox://experiences/start?{}", query.finish())
    }
}

pub fn validate_launch_config(config: &LaunchConfig) -> Result<()> {
    if config.place_id == 0 {
        return Err(AppError::InvalidLaunchArgs("place_id is required".to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{validate_launch_config, LaunchConfig};

    #[test]
    fn handoff_uri_carries_place_and_launch_data() {
        let config = LaunchConfig {
            place_id: 1818,
            launch_data: Some("a b&c".to_string()),
            ..Default::default()
        };

        let uri = config.handoff_uri();
        assert!(uri.starts_with("roblox://experiences/start?placeId=1818"), "got {uri}");
        assert!(uri.contains("launchData=a+b%26c"), "launch data must be encoded: {uri}");
    }

    #[test]
    fn rejects_zero_place_id() {
        assert!(validate_launch_config(&LaunchConfig::default()).is_err());
    }
}
