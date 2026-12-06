// Updater Store - Manages auto-update state
import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { UpdateInfo, UpdaterConfig, DownloadProgress } from '$lib/types';

interface UpdaterState {
  checking: boolean;
  downloading: boolean;
  installing: boolean;
  updateInfo: UpdateInfo | null;
  downloadProgress: DownloadProgress | null;
  error: string | null;
}

function createUpdaterStore() {
  const { subscribe, set, update } = writable<UpdaterState>({
    checking: false,
    downloading: false,
    installing: false,
    updateInfo: null,
    downloadProgress: null,
    error: null,
  });

  let updateListener: (() => void) | null = null;

  return {
    subscribe,
    set,
    update,

    async checkUpdates(): Promise<UpdateInfo> {
      update(s => ({ ...s, checking: true, error: null }));
      try {
        const info = await invoke<UpdateInfo>('check_updates');
        update(s => ({
          ...s,
          checking: false,
          updateInfo: info,
          error: null,
        }));
        return info;
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Failed to check for updates';
        update(s => ({ ...s, checking: false, error: message }));
        return {
          available: false,
          currentVersion: '0.1.0',
          error: message,
        };
      }
    },

    async downloadUpdate(downloadUrl: string): Promise<string> {
      update(s => ({ ...s, downloading: true, downloadProgress: { progress: 0, downloaded: 0, total: 0 }, error: null }));
      
      // Listen for progress events
      const progressListener = await listen<DownloadProgress>('ruas://event', (event) => {
        const payload = event.payload as { event: string; payload: unknown };
        if (payload.event === 'UpdaterEvent') {
          const updaterEvent = payload.payload as { type: string; data: unknown };
          if (updaterEvent.type === 'DownloadProgress') {
            const data = updaterEvent.data as DownloadProgress;
            update(s => ({ ...s, downloadProgress: data }));
          }
        }
      });

      try {
        const path = await invoke<string>('download_update', { downloadUrl });
        update(s => ({ ...s, downloading: false, downloadProgress: null }));
        progressListener();
        return path;
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Download failed';
        update(s => ({ ...s, downloading: false, downloadProgress: null, error: message }));
        progressListener();
        throw err;
      }
    },

    async installUpdate(path: string): Promise<void> {
      update(s => ({ ...s, installing: true, error: null }));
      try {
        await invoke('install_update', { path });
        update(s => ({ ...s, installing: false, updateInfo: { ...s.updateInfo!, available: false } }));
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Install failed';
        update(s => ({ ...s, installing: false, error: message }));
        throw err;
      }
    },

    async updateConfig(config: Partial<UpdaterConfig>): Promise<void> {
      update(s => ({ ...s, error: null }));
      try {
        await invoke('update_updater_settings', { config });
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Failed to update settings';
        update(s => ({ ...s, error: message }));
        throw err;
      }
    },

    initListeners: async () => {
      if (updateListener) return;
      
      try {
        updateListener = await listen('ruas://event', (event) => {
          const payload = event.payload as { event: string; payload: unknown };
          if (payload.event === 'UpdaterEvent') {
            const updaterEvent = payload.payload as { type: string; data: unknown };
            
            if (updaterEvent.type === 'UpdateAvailable') {
              const data = updaterEvent.data as { version: string; changelog: string; downloadUrl: string };
              update(s => ({
                ...s,
                updateInfo: {
                  available: true,
                  currentVersion: s.updateInfo?.currentVersion ?? '0.1.0',
                  latestVersion: data.version,
                  releaseName: data.version,
                  changelog: data.changelog,
                  downloadUrl: data.downloadUrl,
                },
              }));
            } else if (updaterEvent.type === 'UpdateNotAvailable') {
              update(s => ({
                ...s,
                updateInfo: {
                  available: false,
                  currentVersion: (updaterEvent.data as { currentVersion: string }).currentVersion,
                },
              }));
            } else if (updaterEvent.type === 'DownloadProgress') {
              const data = updaterEvent.data as DownloadProgress;
              update(s => ({ ...s, downloadProgress: data }));
            } else if (updaterEvent.type === 'DownloadComplete') {
              update(s => ({ ...s, downloading: false, downloadProgress: null }));
            } else if (updaterEvent.type === 'DownloadFailed') {
              const data = updaterEvent.data as { error: string };
              update(s => ({ ...s, downloading: false, downloadProgress: null, error: data.error }));
            } else if (updaterEvent.type === 'InstallComplete') {
              update(s => ({ ...s, installing: false }));
            } else if (updaterEvent.type === 'InstallFailed') {
              const data = updaterEvent.data as { error: string };
              update(s => ({ ...s, installing: false, error: data.error }));
            }
          }
        });
      } catch {
        // Ignore
      }
    },

    cleanup: () => {
      if (updateListener) {
        updateListener();
        updateListener = null;
      }
    },

    dismissUpdate: () => update(s => ({ ...s, updateInfo: { ...s.updateInfo!, available: false } })),
    clearError: () => update(s => ({ ...s, error: null })),
  };
}

export const updaterStore = createUpdaterStore();

// Derived stores
export const updateAvailable = derived(updaterStore, $s => $s.updateInfo?.available ?? false);
export const updateInfo = derived(updaterStore, $s => $s.updateInfo);
export const isChecking = derived(updaterStore, $s => $s.checking);
export const isDownloading = derived(updaterStore, $s => $s.downloading);
export const isInstalling = derived(updaterStore, $s => $s.installing);
export const downloadProgress = derived(updaterStore, $s => $s.downloadProgress);
export const updaterError = derived(updaterStore, $s => $s.error);