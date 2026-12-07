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
  DiagnosticsReport,
  FastFlagsState,
  ModsState,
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

// Windows: make RuaS the handler for roblox:// and roblox-player:// links
// Returns null when the current handler cannot be read (e.g. outside the desktop app).
export async function isProtocolHandlerRegistered(): Promise<boolean> {
  return invoke<boolean>('is_protocol_handler_registered');
}

export async function setProtocolHandler(enabled: boolean): Promise<void> {
  return invoke('set_protocol_handler', { enabled });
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

// Tweaks - FastFlags, mods, multi-instance
export async function getFastFlags(): Promise<FastFlagsState> {
  return invoke<FastFlagsState>('get_fastflags');
}

export async function saveFastFlags(values: Record<string, string>): Promise<FastFlagsState> {
  return invoke<FastFlagsState>('save_fastflags', { values });
}

export async function setFpsCap(limit: number | null): Promise<FastFlagsState> {
  return invoke<FastFlagsState>('set_fps_cap', { limit });
}

export async function restoreFastFlagsBackup(): Promise<FastFlagsState> {
  return invoke<FastFlagsState>('restore_fastflags_backup');
}

export async function getMods(): Promise<ModsState> {
  return invoke<ModsState>('get_mods');
}

export async function applyMods(): Promise<number> {
  return invoke<number>('apply_mods');
}

export async function setMultiInstance(enabled: boolean): Promise<void> {
  return invoke('set_multi_instance', { enabled });
}

// Diagnostics
export async function getDiagnostics(): Promise<DiagnosticsReport> {
  return invoke<DiagnosticsReport>('get_diagnostics');
}

export async function exportDiagnostics(): Promise<string> {
  return invoke<string>('export_diagnostics');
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