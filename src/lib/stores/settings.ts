// Settings Store - Manages all user settings
import { persisted } from 'svelte-local-storage-store';
import { derived } from 'svelte/store';
import type { SettingsExport, LauncherConfig, UpdaterConfig, UiConfig, AdvancedConfig } from '$lib/types';

const DEFAULT_SETTINGS: SettingsExport = {
  launcher: {
    robloxPath: undefined,
    autoDetect: true,
    launchArgs: [],
    killExisting: false,
    waitForExit: false,
    customClient: undefined,
  },
  updater: {
    enabled: true,
    checkIntervalHours: 4,
    autoDownload: true,
    autoInstall: false,
    channel: 'stable',
    githubRepo: 'lunar/ruas',
  },
  ui: {
    theme: 'system',
    accentColor: '#2a7fff',
    animationsEnabled: true,
    reducedMotion: false,
    compactMode: false,
    language: 'en',
    startMinimized: false,
    minimizeToTray: true,
  },
  advanced: {
    logLevel: 'info',
    debugMode: false,
    telemetryEnabled: false,
    hardwareAcceleration: true,
    customCss: undefined,
    experimentalFeatures: false,
  },
};

function createSettingsStore() {
  const { subscribe, set, update } = persisted<SettingsExport>('ruas-settings', DEFAULT_SETTINGS, {
    serializer: {
      parse: (v) => JSON.parse(v),
      stringify: (v) => JSON.stringify(v),
    },
  });

  return {
    subscribe,
    set,
    update,
    reset: () => set(DEFAULT_SETTINGS),
    updateLauncher: (config: Partial<LauncherConfig>) =>
      update(s => ({ ...s, launcher: { ...s.launcher, ...config } })),
    updateUpdater: (config: Partial<UpdaterConfig>) =>
      update(s => ({ ...s, updater: { ...s.updater, ...config } })),
    updateUi: (config: Partial<UiConfig>) =>
      update(s => ({ ...s, ui: { ...s.ui, ...config } })),
    updateAdvanced: (config: Partial<AdvancedConfig>) =>
      update(s => ({ ...s, advanced: { ...s.advanced, ...config } })),
    export: () => {
      let result: SettingsExport = DEFAULT_SETTINGS;
      subscribe(s => { result = s; })();
      return JSON.stringify(result, null, 2);
    },
    import: (json: string) => {
      try {
        const parsed = JSON.parse(json) as SettingsExport;
        set(parsed);
        return true;
      } catch {
        return false;
      }
    },
  };
}

export const settingsStore = createSettingsStore();

// Derived stores for easy access
export const launcherSettings = derived(settingsStore, $s => $s.launcher);
export const updaterSettings = derived(settingsStore, $s => $s.updater);
export const uiSettings = derived(settingsStore, $s => $s.ui);
export const advancedSettings = derived(settingsStore, $s => $s.advanced);