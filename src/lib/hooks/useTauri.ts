// Tauri API Hook - Wrapper for Tauri commands and events
import { invoke } from '@tauri-apps/api/core';
import { listen, emit } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { UseTauriReturn } from '$lib/types';

export function useTauri(): UseTauriReturn {
  const invokeCommand = async <T>(command: string, args?: Record<string, unknown>): Promise<T> => {
    return invoke<T>(command, args);
  };

  const listenEvent = async <T>(event: string, handler: (event: T) => void): Promise<() => void> => {
    return listen<T>(event, received => handler(received.payload));
  };

  const emitEvent = async (event: string, payload?: unknown): Promise<void> => {
    return emit(event, payload);
  };

  return {
    invoke: invokeCommand,
    listen: listenEvent,
    emit: emitEvent,
  };
}

// Window controls
export function useWindow() {
  const appWindow = getCurrentWindow();

  return {
    minimize: () => appWindow.minimize(),
    maximize: () => appWindow.maximize(),
    unmaximize: () => appWindow.unmaximize(),
    close: () => appWindow.close(),
    toggleMaximize: async () => {
      const isMaximized = await appWindow.isMaximized();
      if (isMaximized) {
        await appWindow.unmaximize();
      } else {
        await appWindow.maximize();
      }
    },
    setFullscreen: (fullscreen: boolean) => appWindow.setFullscreen(fullscreen),
    setTitle: (title: string) => appWindow.setTitle(title),
    show: () => appWindow.show(),
    hide: () => appWindow.hide(),
    focus: () => appWindow.setFocus(),
    onCloseRequested: (handler: (event: { preventDefault: () => void }) => void) =>
      appWindow.onCloseRequested(handler),
  };
}

// Shell commands
export function useShell() {
  return {
    async open(url: string): Promise<void> {
      const { openUrl } = await import('@tauri-apps/plugin-opener');
      return openUrl(url);
    },
    async openPath(path: string): Promise<void> {
      const { openPath } = await import('@tauri-apps/plugin-opener');
      return openPath(path);
    },
    async revealItemInDir(path: string): Promise<void> {
      const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
      return revealItemInDir(path);
    },
  };
}
