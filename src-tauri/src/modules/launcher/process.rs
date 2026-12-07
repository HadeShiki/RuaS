use crate::core::{AppError, Result};
use std::path::Path;
use tokio::process::Command;
use std::process::Stdio;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn};
use sysinfo::{System, Pid};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RobloxProcess {
    pub pid: u32,
    pub place_id: Option<u64>,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub executable_path: String,
}

pub struct ProcessManager {
    active_processes: Arc<Mutex<Vec<RobloxProcess>>>,
    system: Arc<Mutex<System>>,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            active_processes: Arc::new(Mutex::new(Vec::new())),
            system: Arc::new(Mutex::new(System::new_all())),
        }
    }

    pub async fn launch(
        &self,
        executable: &Path,
        args: &[String],
        working_dir: Option<&Path>,
        place_id: Option<u64>,
    ) -> Result<u32> {
        info!("Launching Roblox: {} {:?}", executable.display(), args);

        let mut cmd = Command::new(executable);
        cmd.args(args);

        if let Some(dir) = working_dir {
            cmd.current_dir(dir);
        } else if let Some(parent) = executable.parent() {
            cmd.current_dir(parent);
        }

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().map_err(|e| {
            AppError::Process(format!("Failed to spawn process: {}", e))
        })?;

        let pid = child.id().ok_or_else(|| AppError::Process("Failed to get process ID".to_string()))?;

        let process_info = RobloxProcess {
            pid,
            place_id,
            started_at: chrono::Utc::now(),
            executable_path: executable.display().to_string(),
        };

        self.active_processes.lock().await.push(process_info);

        let processes = self.active_processes.clone();
        tokio::spawn(async move {
            let _ = child.wait().await;
            Self::remove_process(&processes, pid).await;
        });

        info!("Roblox launched with PID: {}", pid);
        Ok(pid)
    }

    async fn remove_process(processes: &Arc<Mutex<Vec<RobloxProcess>>>, pid: u32) {
        let mut list = processes.lock().await;
        if let Some(pos) = list.iter().position(|p| p.pid == pid) {
            let removed = list.remove(pos);
            info!("Roblox process {} exited", removed.pid);
        }
    }

    pub async fn get_active_processes(&self) -> Vec<RobloxProcess> {
        self.refresh().await;
        self.active_processes.lock().await.clone()
    }

    pub async fn is_running(&self, pid: u32) -> bool {
        self.refresh().await;
        self.active_processes.lock().await.iter().any(|p| p.pid == pid)
    }

    pub async fn kill_process(&self, pid: u32) -> Result<bool> {
        self.refresh().await;

        let process = {
            let list = self.active_processes.lock().await;
            list.iter().find(|p| p.pid == pid).cloned()
        };

        if let Some(proc) = process {
            #[cfg(target_os = "windows")]
            {
                use std::process::Command;
                let output = Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/F", "/T"])
                    .output()
                    .map_err(|e| AppError::Process(format!("Failed to kill process: {}", e)))?;

                if output.status.success() {
                    ProcessManager::remove_process(&self.active_processes, pid).await;
                    return Ok(true);
                }
            }

            #[cfg(not(target_os = "windows"))]
            {
                use std::process::Command;
                let output = Command::new("kill")
                    .args(["-9", &pid.to_string()])
                    .output()
                    .map_err(|e| AppError::Process(format!("Failed to kill process: {}", e)))?;

                if output.status.success() {
                    ProcessManager::remove_process(&self.active_processes, pid).await;
                    return Ok(true);
                }
            }

            warn!("Failed to kill process {}", pid);
        }

        Ok(false)
    }

    pub async fn kill_all(&self) -> Result<usize> {
        self.refresh().await;
        let pids: Vec<u32> = self.active_processes.lock().await.iter().map(|p| p.pid).collect();
        let mut killed = 0;

        for pid in pids {
            if self.kill_process(pid).await.unwrap_or(false) {
                killed += 1;
            }
        }

        Ok(killed)
    }

    async fn refresh(&self) {
        let mut system = self.system.lock().await;
        system.refresh_processes();

        let mut processes = self.active_processes.lock().await;
        processes.retain(|p| {
            let pid = Pid::from_u32(p.pid);
            system.process(pid).is_some()
        });
    }

    pub async fn get_process_info(&self, pid: u32) -> Option<RobloxProcess> {
        self.refresh().await;
        self.active_processes.lock().await.iter().find(|p| p.pid == pid).cloned()
    }
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

/// ถือ handle ของ process ไว้เพื่ออ่าน exit code ได้แม้ process ปิดไปแล้ว
#[cfg(target_os = "windows")]
pub struct ExitProbe {
    handle: isize,
}

#[cfg(target_os = "windows")]
impl ExitProbe {
    pub fn open(pid: u32) -> Option<Self> {
        use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

        unsafe {
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
                .ok()
                .map(|handle| Self {
                    handle: handle.0 as isize,
                })
        }
    }

    /// None ขณะ process ยังรันอยู่ (STILL_ACTIVE = 259)
    pub fn exit_code(&self) -> Option<i32> {
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::Threading::GetExitCodeProcess;

        unsafe {
            let handle = HANDLE(self.handle as *mut _);
            let mut code: u32 = 0;
            GetExitCodeProcess(handle, &mut code).ok()?;
            (code != 259).then_some(code as i32)
        }
    }
}

#[cfg(target_os = "windows")]
impl Drop for ExitProbe {
    fn drop(&mut self) {
        use windows::Win32::Foundation::{CloseHandle, HANDLE};

        unsafe {
            let _ = CloseHandle(HANDLE(self.handle as *mut _));
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub struct ExitProbe;

#[cfg(not(target_os = "windows"))]
impl ExitProbe {
    pub fn open(_pid: u32) -> Option<Self> {
        None
    }

    pub fn exit_code(&self) -> Option<i32> {
        None
    }
}

pub fn find_roblox_processes() -> Vec<u32> {
    let mut system = System::new_all();
    system.refresh_processes();

    system.processes()
        .iter()
        .filter(|(_, p)| {
            let name = p.name().to_lowercase();
            name.contains("roblox") && (name.contains("player") || name.contains("beta"))
        })
        .map(|(pid, _)| pid.as_u32())
        .collect()
}