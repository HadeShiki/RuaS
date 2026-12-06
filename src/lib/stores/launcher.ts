// Launcher Store - Manages Roblox game launching state
import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { LaunchRequest, LaunchResponse, RobloxProcessInfo } from '$lib/types';

interface LauncherState {
  isLaunching: boolean;
  lastLaunch: LaunchResponse | null;
  processes: RobloxProcessInfo[];
  robloxPath: string | null;
  error: string | null;
}

function createLauncherStore() {
  const { subscribe, set, update } = writable<LauncherState>({
    isLaunching: false,
    lastLaunch: null,
    processes: [],
    robloxPath: null,
    error: null,
  });

  let processesListener: (() => void) | null = null;

  return {
    subscribe,
    set,
    update,

    async detectRoblox(): Promise<string | null> {
      update(s => ({ ...s, error: null }));
      try {
        const path = await invoke<string | null>('detect_roblox');
        if (path) {
          update(s => ({ ...s, robloxPath: path }));
        }
        return path;
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Failed to detect Roblox';
        update(s => ({ ...s, error: message }));
        return null;
      }
    },

    async getRobloxPath(): Promise<string | null> {
      try {
        const path = await invoke<string | null>('get_roblox_path');
        if (path) {
          update(s => ({ ...s, robloxPath: path }));
        }
        return path;
      } catch {
        return null;
      }
    },

    async setRobloxPath(path: string): Promise<void> {
      update(s => ({ ...s, error: null }));
      try {
        await invoke('set_roblox_path', { path });
        update(s => ({ ...s, robloxPath: path }));
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Failed to set Roblox path';
        update(s => ({ ...s, error: message }));
        throw err;
      }
    },

    async launchGame(request: LaunchRequest): Promise<LaunchResponse> {
      update(s => ({ ...s, isLaunching: true, error: null }));
      try {
        const response = await invoke<LaunchResponse>('launch_game', { request });
        update(s => ({
          ...s,
          isLaunching: false,
          lastLaunch: response,
          error: response.success ? null : response.error ?? 'Launch failed',
        }));
        return response;
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Launch failed';
        update(s => ({ ...s, isLaunching: false, error: message }));
        return {
          success: false,
          placeId: request.placeId,
          error: message,
        };
      }
    },

    async launchFromUrl(url: string): Promise<LaunchResponse> {
      update(s => ({ ...s, isLaunching: true, error: null }));
      try {
        const response = await invoke<LaunchResponse>('launch_from_url', { url });
        update(s => ({
          ...s,
          isLaunching: false,
          lastLaunch: response,
          error: response.success ? null : response.error ?? 'Launch failed',
        }));
        return response;
      } catch (err) {
        const message = err instanceof Error ? err.message : 'Launch failed';
        update(s => ({ ...s, isLaunching: false, error: message }));
        return {
          success: false,
          placeId: 0,
          error: message,
        };
      }
    },

    async getProcesses(): Promise<RobloxProcessInfo[]> {
      try {
        const processes = await invoke<RobloxProcessInfo[]>('get_active_processes');
        update(s => ({ ...s, processes }));
        return processes;
      } catch {
        return [];
      }
    },

    async killProcess(pid: number): Promise<boolean> {
      try {
        const result = await invoke<boolean>('kill_process', { pid });
        if (result) {
          update(s => ({
            ...s,
            processes: s.processes.filter(p => p.pid !== pid),
          }));
        }
        return result;
      } catch {
        return false;
      }
    },

    async killAllProcesses(): Promise<number> {
      try {
        const count = await invoke<number>('kill_all_processes');
        update(s => ({ ...s, processes: [] }));
        return count;
      } catch {
        return 0;
      }
    },

    initListeners: async () => {
      if (processesListener) return;
      
      try {
        processesListener = await listen<RobloxProcessInfo[]>('ruas://event', (event) => {
          if (event.payload && typeof event.payload === 'object' && 'event' in event.payload) {
            const payload = event.payload as { event: string; payload: unknown };
            if (payload.event === 'LauncherEvent') {
              const launcherEvent = payload.payload as { type: string; data: unknown };
              if (launcherEvent.type === 'GameLaunched' || launcherEvent.type === 'GameClosed') {
                get(launcherStore).getProcesses();
              }
            }
          }
        });
      } catch {
        // Ignore listener errors
      }
    },

    cleanup: () => {
      if (processesListener) {
        processesListener();
        processesListener = null;
      }
    },

    clearError: () => update(s => ({ ...s, error: null })),
  };
}

export const launcherStore = createLauncherStore();

// Derived stores
export const isLaunching = derived(launcherStore, $s => $s.isLaunching);
export const activeProcesses = derived(launcherStore, $s => $s.processes);
export const robloxPath = derived(launcherStore, $s => $s.robloxPath);
export const launchError = derived(launcherStore, $s => $s.error);