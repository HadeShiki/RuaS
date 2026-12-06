// Settings Hook
import { settingsStore, launcherSettings, updaterSettings, uiSettings, advancedSettings } from '$lib/stores/settings';
import type { UseSettingsReturn, SettingsExport, LauncherConfig, UpdaterConfig, UiConfig, AdvancedConfig } from '$lib/types';

export function useSettings(): UseSettingsReturn {
  return {
    get config() {
      let result: SettingsExport | null = null;
      settingsStore.subscribe(s => { result = s; })();
      return result;
    },
    get loading() { return false; },
    get error() { return null; },
    updateLauncher: (config: Partial<LauncherConfig>) => settingsStore.updateLauncher(config),
    updateUpdater: (config: Partial<UpdaterConfig>) => settingsStore.updateUpdater(config),
    updateUi: (config: Partial<UiConfig>) => settingsStore.updateUi(config),
    updateAdvanced: (config: Partial<AdvancedConfig>) => settingsStore.updateAdvanced(config),
    reset: () => settingsStore.reset(),
    export: () => settingsStore.export(),
    import: (json: string) => settingsStore.import(json),
  };
}

// Individual setting hooks for more granular reactivity
export function useLauncherSettings() {
  return { subscribe: launcherSettings.subscribe };
}

export function useUpdaterSettings() {
  return { subscribe: updaterSettings.subscribe };
}

export function useUISettings() {
  return { subscribe: uiSettings.subscribe };
}

export function useAdvancedSettings() {
  return { subscribe: advancedSettings.subscribe };
}