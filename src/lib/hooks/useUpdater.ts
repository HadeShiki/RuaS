// Updater Hook
import { updaterStore, updateAvailable, updateInfo, isChecking, isDownloading, isInstalling, downloadProgress, updaterError } from '$lib/stores/updater';
import { notifications } from '$lib/stores/notifications';
import type { UseUpdaterReturn, UpdateInfo, UpdaterConfig, DownloadProgress } from '$lib/types';

export function useUpdater(): UseUpdaterReturn {
  return {
    checkUpdates: async (): Promise<UpdateInfo> => {
      const info = await updaterStore.checkUpdates();
      if (info.available) {
        notifications.info('Update Available', `Version ${info.latestVersion} is ready to download`, 10000);
      }
      return info;
    },
    downloadUpdate: (url: string) => updaterStore.downloadUpdate(url),
    installUpdate: (path: string) => updaterStore.installUpdate(path),
    updateConfig: (config: Partial<UpdaterConfig>) => updaterStore.updateConfig(config),
    get config() {
      let result: UpdaterConfig | null = null;
      updaterStore.subscribe(s => { 
        if (s.updateInfo) {
          // We need to get the full config from settings store
        }
      })();
      // This would need the settings store for full config
      return result;
    },
    get loading() { 
      let loading = false;
      isChecking.subscribe(v => { loading = loading || v; })();
      isDownloading.subscribe(v => { loading = loading || v; })();
      isInstalling.subscribe(v => { loading = loading || v; })();
      return loading;
    },
    get error() { 
      let err: Error | null = null;
      updaterError.subscribe(e => { err = e ? new Error(e) : null; })();
      return err;
    },
  };
}

// Derived stores
export { updateAvailable, updateInfo, isChecking, isDownloading, isInstalling, downloadProgress, updaterError };

// Reactive versions
export function useUpdateAvailable() {
  return { subscribe: updateAvailable.subscribe };
}

export function useUpdateInfo() {
  return { subscribe: updateInfo.subscribe };
}

export function useDownloadProgress() {
  return { subscribe: downloadProgress.subscribe };
}

export function useUpdaterError() {
  return { subscribe: updaterError.subscribe };
}