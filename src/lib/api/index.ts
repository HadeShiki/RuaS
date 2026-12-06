// API - Backend communication layer
import { invoke } from '@tauri-apps/api/core';
import type { 
  AppInfo, 
  LaunchRequest, 
  LaunchResponse, 
  RobloxProcessInfo, 
  UpdateInfo, 
  SettingsExport,
  LauncherConfig,
  UpdaterConfig,
  UiConfig,
  AdvancedConfig,
} from '$lib/types';

// App Info
export async function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>('get_app_info');
}

// Launcher
export async function detectRoblox(): Promise<string | null> {
  return invoke<string | null>('detect_roblox');
}

export async function getRobloxPath(): Promise<string | null> {
  return invoke<string | null>('get_roblox_path');
}

export async function setRobloxPath(path: string): Promise<void> {
  return invoke('set_roblox_path', { path });
}

export async function launchGame(request: LaunchRequest): Promise<LaunchResponse> {
  return invoke<LaunchResponse>('launch_game', { request });
}

export async function launchFromUrl(url: string): Promise<LaunchResponse> {
  return invoke<LaunchResponse>('launch_from_url', { url });
}

export async function getActiveProcesses(): Promise<RobloxProcessInfo[]> {
  return invoke<RobloxProcessInfo[]>('get_active_processes');
}

export async function killProcess(pid: number): Promise<boolean> {
  return invoke<boolean>('kill_process', { pid });
}

export async function killAllProcesses(): Promise<number> {
  return invoke<number>('kill_all_processes');
}

// Updater
export async function checkUpdates(): Promise<UpdateInfo> {
  return invoke<UpdateInfo>('check_updates');
}

export async function downloadUpdate(downloadUrl: string): Promise<string> {
  return invoke<string>('download_update', { downloadUrl });
}

export async function installUpdate(path: string): Promise<void> {
  return invoke('install_update', { path });
}

// Settings
export async function getSettings(): Promise<SettingsExport> {
  return invoke<SettingsExport>('get_settings');
}

export async function updateLauncherSettings(config: LauncherConfig): Promise<void> {
  return invoke('update_launcher_settings', { config });
}

export async function updateUpdaterSettings(config: UpdaterConfig): Promise<void> {
  return invoke('update_updater_settings', { config });
}

export async function updateUiSettings(config: UiConfig): Promise<void> {
  return invoke('update_ui_settings', { config });
}

export async function updateAdvancedSettings(config: AdvancedConfig): Promise<void> {
  return invoke('update_advanced_settings', { config });
}

export async function resetSettings(): Promise<void> {
  return invoke('reset_settings');
}

export async function exportSettings(): Promise<string> {
  return invoke<string>('export_settings');
}

export async function importSettings(json: string): Promise<void> {
  return invoke('import_settings', { json });
}

// System
export async function openExternal(url: string): Promise<void> {
  return invoke('open_external', { url });
}

export async function showInFolder(path: string): Promise<void> {
  return invoke('show_in_folder', { path });
}

export async function getSystemInfo(): Promise<Record<string, unknown>> {
  return invoke<Record<string, unknown>>('get_system_info');
}