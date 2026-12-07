// Launcher Store - Manages Roblox game launching state
import { writable, derived } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { notifications } from '$lib/stores/notifications';
import type { LaunchRequest, LaunchResponse, RobloxProcessInfo } from '$lib/types';

interface LauncherState {
  isLaunching: boolean;
  lastLaunch: LaunchResponse | null;
  processes: RobloxProcessInfo[];
  robloxPath: string | null;
  error: string | null;
}

interface BackendEvent {
  event: string;
  payload: unknown;
}

function describeError(err: unknown, fallback: string): string {
  return err instanceof Error ? err.message : typeof err === 'string' ? err : fallback;
}

function createLauncherStore() {
  const { subscribe, set, update } = writable<LauncherState>({
    isLaunching: false,
    lastLaunch: null,
    processes: [],
    robloxPath: null,
    error: null,
  });

  let stopListening: (() => void) | null = null;

  async function detectRoblox(): Promise<string | null> {
    update(s => ({ ...s, error: null }));
    try {
      const path = await invoke<string | null>('detect_roblox');
      if (path) {
        update(s => ({ ...s, robloxPath: path }));
      }
      return path;
    } catch (err) {
      update(s => ({ ...s, error: describeError(err, 'Failed to detect Roblox') }));
      return null;
    }
  }

  async function getRobloxPath(): Promise<string | null> {
    try {
      const path = await invoke<string | null>('get_roblox_path');
      if (path) {
        update(s => ({ ...s, robloxPath: path }));
      }
      return path;
    } catch {
      return null;
    }
  }

  async function setRobloxPath(path: string): Promise<void> {
    update(s => ({ ...s, error: null }));
    try {
      await invoke('set_roblox_path', { path });
      update(s => ({ ...s, robloxPath: path }));
    } catch (err) {
      update(s => ({ ...s, error: describeError(err, 'Failed to set Roblox path') }));
      throw err;
    }
  }

  async function getProcesses(): Promise<RobloxProcessInfo[]> {
    try {
      const processes = await invoke<RobloxProcessInfo[]>('get_active_processes');
      update(s => ({ ...s, processes }));
      return processes;
    } catch {
      return [];
    }
  }

  async function trackLaunch(request: LaunchRequest, command: string, args: Record<string, unknown>) {
    update(s => ({ ...s, isLaunching: true, error: null }));
    try {
      const response = await invoke<LaunchResponse>(command, args);
      update(s => ({
        ...s,
        isLaunching: false,
        lastLaunch: response,
        error: response.success ? null : response.error ?? 'Launch failed',
      }));
      return response;
    } catch (err) {
      const message = describeError(err, 'Launch failed');
      update(s => ({ ...s, isLaunching: false, error: message }));
      return { success: false, placeId: request.placeId, error: message };
    }
  }

  return {
    subscribe,
    set,
    update,
    detectRoblox,
    getRobloxPath,
    setRobloxPath,
    getProcesses,

    launchGame: (request: LaunchRequest) => trackLaunch(request, 'launch_game', { request }),

    launchFromUrl: (url: string) =>
      trackLaunch({ placeId: 0, isPlayTogether: false, customArgs: [] }, 'launch_from_url', { url }),

    async killProcess(pid: number): Promise<boolean> {
      try {
        const result = await invoke<boolean>('kill_process', { pid });
        if (result) {
          update(s => ({ ...s, processes: s.processes.filter(p => p.pid !== pid) }));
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

    async initListeners(): Promise<void> {
      if (stopListening) return;

      try {
        stopListening = await listen<BackendEvent>('ruas://event', event => {
          const { event: name, payload } = event.payload;
          if (name !== 'LauncherEvent') return;

          const launcherEvent = payload as {
            type?: string;
            data?: { pid?: number; error?: string; exitCode?: number | null };
          };

          if (launcherEvent.type === 'GameLaunched' || launcherEvent.type === 'GameClosed') {
            void getProcesses();
          }

          // handoff ไม่มี pid กลับมา — event นี้คือหลักฐานเดียวว่าเกมขึ้นจริง
          if (launcherEvent.type === 'GameLaunchFailed') {
            notifications.error(
              'Roblox Did Not Start',
              launcherEvent.data?.error ?? 'The Roblox client did not open'
            );
          } else if (launcherEvent.type === 'GameClosed') {
            const code = launcherEvent.data?.exitCode;
            notifications.info(
              'Roblox Closed',
              code == null ? 'The game session ended' : `The game exited with code ${code}`
            );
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

    clearError: () => update(s => ({ ...s, error: null })),
  };
}

export const launcherStore = createLauncherStore();

// Derived stores
export const isLaunching = derived(launcherStore, $s => $s.isLaunching);
export const activeProcesses = derived(launcherStore, $s => $s.processes);
export const robloxPath = derived(launcherStore, $s => $s.robloxPath);
export const launchError = derived(launcherStore, $s => $s.error);
