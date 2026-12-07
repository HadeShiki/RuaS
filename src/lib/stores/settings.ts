// Settings Store - Manages all user settings
import { derived, get, writable } from 'svelte/store';
import { browser } from '$app/environment';
import type { SettingsExport, LauncherConfig, UpdaterConfig, UiConfig, AdvancedConfig } from '$lib/types';

export const DEFAULT_SETTINGS: SettingsExport = {
  launcher: {
    robloxPath: undefined,
    autoDetect: true,
    launchArgs: [],
    killExisting: false,
    waitForExit: false,
    customClient: undefined,
    multiInstance: false,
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
    accentColor: '#38bdf8',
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

const STORAGE_KEY = 'ruas-settings';
const LEGACY_DEFAULT_ACCENT = '#2a7fff';

function cloneDefaults(): SettingsExport {
  return JSON.parse(JSON.stringify(DEFAULT_SETTINGS)) as SettingsExport;
}

function normalizeSettings(stored: Partial<SettingsExport>): SettingsExport {
  const ui = { ...DEFAULT_SETTINGS.ui, ...stored.ui };
  // Older builds persisted the previous default accent; move it onto the new palette.
  if (ui.accentColor === LEGACY_DEFAULT_ACCENT) ui.accentColor = DEFAULT_SETTINGS.ui.accentColor;

  return {
    launcher: { ...DEFAULT_SETTINGS.launcher, ...stored.launcher },
    updater: { ...DEFAULT_SETTINGS.updater, ...stored.updater },
    ui,
    advanced: { ...DEFAULT_SETTINGS.advanced, ...stored.advanced },
  };
}

function loadSettings(): SettingsExport {
  if (!browser) return cloneDefaults();

  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? normalizeSettings(JSON.parse(raw) as Partial<SettingsExport>) : cloneDefaults();
  } catch {
    return cloneDefaults();
  }
}

const store = writable<SettingsExport>(loadSettings());

if (browser) {
  store.subscribe(value => {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(value));
    } catch {
      // Storage can be unavailable or full; settings stay in memory.
    }
  });
}

function updateSection<K extends keyof SettingsExport>(key: K, patch: Partial<SettingsExport[K]>) {
  store.update(current => ({ ...current, [key]: { ...current[key], ...patch } }));
}

function sectionStore<K extends keyof SettingsExport>(key: K) {
  return {
    subscribe: derived(store, $settings => $settings[key]).subscribe,
    update: (patch: Partial<SettingsExport[K]>) => updateSection(key, patch),
  };
}

export const settingsStore = {
  subscribe: store.subscribe,
  set: store.set,
  update: store.update,
  reset: () => store.set(cloneDefaults()),
  updateLauncher: (config: Partial<LauncherConfig>) => updateSection('launcher', config),
  updateUpdater: (config: Partial<UpdaterConfig>) => updateSection('updater', config),
  updateUi: (config: Partial<UiConfig>) => updateSection('ui', config),
  updateAdvanced: (config: Partial<AdvancedConfig>) => updateSection('advanced', config),
  export: () => JSON.stringify(get(store), null, 2),
  import: (json: string): boolean => {
    try {
      store.set(normalizeSettings(JSON.parse(json) as Partial<SettingsExport>));
      return true;
    } catch {
      return false;
    }
  },
};

export const launcherSettings = sectionStore('launcher');
export const updaterSettings = sectionStore('updater');
export const uiSettings = sectionStore('ui');
export const advancedSettings = sectionStore('advanced');
