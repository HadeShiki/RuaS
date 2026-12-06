use crate::core::{AppError, Result};
use crate::modules::launcher::protocol::LaunchParams;
use std::path::Path;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LaunchConfig {
    pub place_id: u64,
    pub job_id: Option<String>,
    pub game_instance_id: Option<String>,
    pub is_play_together: bool,
    pub launch_data: Option<String>,
    pub custom_args: Vec<String>,
    pub authentication_ticket: Option<String>,
    pub locale: Option<String>,
    pub graphics_mode: Option<GraphicsMode>,
    pub disable_beta: bool,
    pub no_graphics: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum GraphicsMode {
    Automatic,
    Direct3D11,
    Direct3D12,
    OpenGL,
    Metal,
    Vulkan,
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
            authentication_ticket: None,
            locale: None,
            graphics_mode: None,
            disable_beta: false,
            no_graphics: false,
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
            ..Default::default()
        }
    }

    pub fn build_args(&self, roblox_path: &Path) -> Vec<String> {
        let mut args = Vec::new();

        args.push("--app".to_string());

        let mut launch_string = format!("roblox-player:1+launchmode:play+gameinfo:{}", self.place_id);

        if let Some(job_id) = &self.job_id {
            launch_string.push_str(&format!("+jobId:{}", job_id));
        }

        if let Some(instance_id) = &self.game_instance_id {
            launch_string.push_str(&format!("+gameInstanceId:{}", instance_id));
        }

        if self.is_play_together {
            launch_string.push_str("+isPlayTogether:true");
        }

        if let Some(launch_data) = &self.launch_data {
            launch_string.push_str(&format!("+launchData:{}", launch_data));
        }

        if let Some(ticket) = &self.authentication_ticket {
            launch_string.push_str(&format!("+authTicket:{}", ticket));
        }

        if let Some(locale) = &self.locale {
            launch_string.push_str(&format!("+locale:{}", locale));
        }

        if self.disable_beta {
            launch_string.push_str("+disableBeta:true");
        }

        if self.no_graphics {
            launch_string.push_str("+noGraphics:true");
        }

        args.push(launch_string);

        if let Some(graphics) = &self.graphics_mode {
            args.push(format!("+graphicsMode:{}", graphics.as_str()));
        }

        args.extend(self.custom_args.clone());

        args
    }
}

impl GraphicsMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            GraphicsMode::Automatic => "auto",
            GraphicsMode::Direct3D11 => "d3d11",
            GraphicsMode::Direct3D12 => "d3d12",
            GraphicsMode::OpenGL => "opengl",
            GraphicsMode::Metal => "metal",
            GraphicsMode::Vulkan => "vulkan",
        }
    }
}

pub fn validate_launch_config(config: &LaunchConfig) -> Result<()> {
    if config.place_id == 0 {
        return Err(AppError::InvalidLaunchArgs("place_id is required".to_string()));
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct LaunchContext {
    pub roblox_path: std::path::PathBuf,
    pub config: LaunchConfig,
    pub working_directory: Option<std::path::PathBuf>,
}

impl LaunchContext {
    pub fn new(roblox_path: std::path::PathBuf, config: LaunchConfig) -> Self {
        let working_directory = roblox_path.parent().map(|p| p.to_path_buf());
        Self {
            roblox_path,
            config,
            working_directory,
        }
    }

    pub fn args(&self) -> Vec<String> {
        self.config.build_args(&self.roblox_path)
    }
}