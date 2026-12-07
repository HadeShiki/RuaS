// Settings Store - single source of truth, persisted by the Tauri backend
import { derived, get, writable } from 'svelte/store';
import { browser } from '$app/environment';
import {
  getSettings,
  resetSettings,
  updateAdvancedSettings,
  updateLauncherSettings,
  updateUiSettings,
  updateUpdaterSettings,
} from '$lib/api';
import { themeStore } from './theme';
import type {
  AdvancedConfig,
  LauncherConfig,
  SettingsExport,
  UiConfig,
  UpdaterConfig,
} from '$lib/types';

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
const SYNC_DELAY_MS = 350;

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

function canReachBackend(): boolean {
  return browser && typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

let hydrated = false;
let hydrating = false;
const pendingSync = new Map<keyof SettingsExport, ReturnType<typeof setTimeout>>();

function pushSection(key: keyof SettingsExport): void {
  if (!hydrated || hydrating || !canReachBackend()) return;

  const timer = pendingSync.get(key);
  if (timer) clearTimeout(timer);

  pendingSync.set(
    key,
    setTimeout(() => {
      pendingSync.delete(key);
      const value = get(store)[key];

      void (async () => {
        try {
          if (key === 'launcher') await updateLauncherSettings(value as LauncherConfig);
          else if (key === 'updater') await updateUpdaterSettings(value as UpdaterConfig);
          else if (key === 'ui') await updateUiSettings(value as UiConfig);
          else await updateAdvancedSettings(value as AdvancedConfig);
        } catch (err) {
          console.error(`Could not save ${key} settings`, err);
        }
      })();
    }, SYNC_DELAY_MS)
  );
}

function updateSection<K extends keyof SettingsExport>(key: K, patch: Partial<SettingsExport[K]>) {
  store.update(current => ({ ...current, [key]: { ...current[key], ...patch } }));
  pushSection(key);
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

  /**
   * โหลดค่าจริงจาก backend แทน localStorage
   * คืน true เมื่ออ่านสำเร็จ (ใช้ตัดสินใจว่าจะทับ theme ที่เก็บไว้หรือไม่)
   */
  hydrate: async (): Promise<boolean> => {
    if (!canReachBackend()) return false;

    hydrating = true;
    try {
      const remote = normalizeSettings(await getSettings());
      store.set(remote);
      hydrated = true;
      themeStore.set(remote.ui.theme);
      return true;
    } catch (err) {
      console.error('Could not load settings from the backend', err);
      hydrated = true;
      return false;
    } finally {
      hydrating = false;
    }
  },

  reset: () => {
    store.set(cloneDefaults());
    if (canReachBackend()) {
      void resetSettings().catch(err => console.error('Could not reset backend settings', err));
    }
  },

  updateLauncher: (config: Partial<LauncherConfig>) => updateSection('launcher', config),
  updateUpdater: (config: Partial<UpdaterConfig>) => updateSection('updater', config),
  updateUi: (config: Partial<UiConfig>) => updateSection('ui', config),
  updateAdvanced: (config: Partial<AdvancedConfig>) => updateSection('advanced', config),
  export: () => JSON.stringify(get(store), null, 2),
  import: (json: string): boolean => {
    try {
      store.set(normalizeSettings(JSON.parse(json) as Partial<SettingsExport>));
      (['launcher', 'updater', 'ui', 'advanced'] as const).forEach(pushSection);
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
