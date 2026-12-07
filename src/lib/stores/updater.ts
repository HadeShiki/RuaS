// Updater Store - Manages auto-update state
import { writable, derived } from 'svelte/store';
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

interface BackendEvent {
  event: string;
  payload: unknown;
}

function describeError(err: unknown, fallback: string): string {
  return err instanceof Error ? err.message : typeof err === 'string' ? err : fallback;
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

  let stopListening: (() => void) | null = null;

  return {
    subscribe,
    set,
    update,

    async checkUpdates(): Promise<UpdateInfo> {
      update(s => ({ ...s, checking: true, error: null }));
      try {
        const info = await invoke<UpdateInfo>('check_updates');
        update(s => ({ ...s, checking: false, updateInfo: info, error: null }));
        return info;
      } catch (err) {
        const message = describeError(err, 'Failed to check for updates');
        update(s => ({ ...s, checking: false, error: message }));
        return { available: false, currentVersion: '0.1.0' };
      }
    },

    async downloadUpdate(downloadUrl: string): Promise<string> {
      update(s => ({
        ...s,
        downloading: true,
        downloadProgress: { progress: 0, downloaded: 0, total: 0 },
        error: null,
      }));

      const stopProgress = await listen<BackendEvent>('ruas://event', event => {
        const { event: name, payload } = event.payload;
        if (name !== 'UpdaterEvent') return;

        const updaterEvent = payload as { type?: string; data?: DownloadProgress };
        if (updaterEvent.type === 'DownloadProgress' && updaterEvent.data) {
          update(s => ({ ...s, downloadProgress: updaterEvent.data ?? null }));
        }
      });

      try {
        const path = await invoke<string>('download_update', { downloadUrl });
        update(s => ({ ...s, downloading: false, downloadProgress: null }));
        return path;
      } catch (err) {
        const message = describeError(err, 'Download failed');
        update(s => ({ ...s, downloading: false, downloadProgress: null, error: message }));
        throw err;
      } finally {
        stopProgress();
      }
    },

    async installUpdate(path: string): Promise<void> {
      update(s => ({ ...s, installing: true, error: null }));
      try {
        await invoke('install_update', { path });
        update(s => ({
          ...s,
          installing: false,
          updateInfo: s.updateInfo ? { ...s.updateInfo, available: false } : null,
        }));
      } catch (err) {
        update(s => ({ ...s, installing: false, error: describeError(err, 'Install failed') }));
        throw err;
      }
    },

    async updateConfig(config: Partial<UpdaterConfig>): Promise<void> {
      update(s => ({ ...s, error: null }));
      try {
        await invoke('update_updater_settings', { config });
      } catch (err) {
        update(s => ({ ...s, error: describeError(err, 'Failed to update settings') }));
        throw err;
      }
    },

    async initListeners(): Promise<void> {
      if (stopListening) return;

      try {
        stopListening = await listen<BackendEvent>('ruas://event', event => {
          const { event: name, payload } = event.payload;
          if (name !== 'UpdaterEvent') return;

          const updaterEvent = payload as { type?: string; data?: Record<string, unknown> };
          const data = updaterEvent.data ?? {};

          if (updaterEvent.type === 'UpdateAvailable') {
            update(s => ({
              ...s,
              updateInfo: {
                available: true,
                currentVersion: s.updateInfo?.currentVersion ?? '0.1.0',
                latestVersion: data.version as string | undefined,
                releaseName: data.version as string | undefined,
                changelog: data.changelog as string | undefined,
                downloadUrl: data.downloadUrl as string | undefined,
              },
            }));
          } else if (updaterEvent.type === 'UpdateNotAvailable') {
            update(s => ({
              ...s,
              updateInfo: { available: false, currentVersion: (data.currentVersion as string) ?? '0.1.0' },
            }));
          } else if (updaterEvent.type === 'DownloadProgress') {
            update(s => ({ ...s, downloadProgress: data as unknown as DownloadProgress }));
          } else if (updaterEvent.type === 'DownloadComplete') {
            update(s => ({ ...s, downloading: false, downloadProgress: null }));
          } else if (updaterEvent.type === 'DownloadFailed') {
            update(s => ({
              ...s,
              downloading: false,
              downloadProgress: null,
              error: (data.error as string) ?? 'Download failed',
            }));
          } else if (updaterEvent.type === 'InstallComplete') {
            update(s => ({ ...s, installing: false }));
          } else if (updaterEvent.type === 'InstallFailed') {
            update(s => ({ ...s, installing: false, error: (data.error as string) ?? 'Install failed' }));
          }
        });
      } catch {
        // The event bridge is unavailable outside the desktop app.
      }
    },

    cleanup(): void {
      stopListening?.();
      stopListening = null;
    },

    dismissUpdate: () =>
      update(s => ({
        ...s,
        updateInfo: s.updateInfo ? { ...s.updateInfo, available: false } : null,
      })),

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
