// Launcher Hook
import { launcherStore, isLaunching, activeProcesses, robloxPath, launchError } from '$lib/stores/launcher';
import { notifications } from '$lib/stores/notifications';
import type { UseLauncherReturn, LaunchRequest, LaunchResponse, RobloxProcessInfo } from '$lib/types';

export function useLauncher(): UseLauncherReturn {
  return {
    launchGame: async (request: LaunchRequest): Promise<LaunchResponse> => {
      const response = await launcherStore.launchGame(request);
      if (!response.success) {
        notifications.error('Launch Failed', response.error ?? 'Unknown error');
      }
      return response;
    },
    launchFromUrl: async (url: string): Promise<LaunchResponse> => {
      const response = await launcherStore.launchFromUrl(url);
      if (!response.success) {
        notifications.error('Launch Failed', response.error ?? 'Unknown error');
      }
      return response;
    },
    getProcesses: () => launcherStore.getProcesses(),
    killProcess: (pid: number) => launcherStore.killProcess(pid),
    killAll: () => launcherStore.killAllProcesses(),
    detectRoblox: () => launcherStore.detectRoblox(),
    getRobloxPath: () => launcherStore.getRobloxPath(),
    setRobloxPath: (path: string) => launcherStore.setRobloxPath(path),
  };
}

// Derived stores for easy access
export { isLaunching, activeProcesses, robloxPath, launchError };

// Reactive versions (for use in components)
export function useLaunching() {
  return { subscribe: isLaunching.subscribe };
}

export function useActiveProcesses() {
  return { subscribe: activeProcesses.subscribe };
}

export function useRobloxPath() {
  return { subscribe: robloxPath.subscribe };
}

export function useLaunchError() {
  return { subscribe: launchError.subscribe };
}