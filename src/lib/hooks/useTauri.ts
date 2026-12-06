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
    return listen<T>(event, handler);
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
  const window = getCurrentWindow();

  return {
    minimize: () => window.minimize(),
    maximize: () => window.maximize(),
    unmaximize: () => window.unmaximize(),
    close: () => window.close(),
    toggleMaximize: async () => {
      const isMaximized = await window.isMaximized();
      if (isMaximized) {
        await window.unmaximize();
      } else {
        await window.maximize();
      }
    },
    setFullscreen: (fullscreen: boolean) => window.setFullscreen(fullscreen),
    setTitle: (title: string) => window.setTitle(title),
    show: () => window.show(),
    hide: () => window.hide(),
    focus: () => window.focus(),
    onCloseRequested: (handler: () => boolean | Promise<boolean>) => window.onCloseRequested(handler),
  };
}

// Clipboard
export async function useClipboard() {
  const { writeText, readText } = await import('@tauri-apps/plugin-clipboard-manager');
  
  return {
    write: writeText,
    read: readText,
  };
}

// File system
export function useFileSystem() {
  return {
    async readTextFile(path: string): Promise<string> {
      const { readTextFile } = await import('@tauri-apps/plugin-fs');
      return readTextFile(path);
    },
    async writeTextFile(path: string, contents: string): Promise<void> {
      const { writeTextFile } = await import('@tauri-apps/plugin-fs');
      return writeTextFile(path, contents);
    },
    async readDir(path: string): Promise<string[]> {
      const { readDir } = await import('@tauri-apps/plugin-fs');
      return readDir(path);
    },
    async createDir(path: string, options?: { recursive?: boolean }): Promise<void> {
      const { createDir } = await import('@tauri-apps/plugin-fs');
      return createDir(path, options);
    },
    async removeFile(path: string): Promise<void> {
      const { removeFile } = await import('@tauri-apps/plugin-fs');
      return removeFile(path);
    },
    async removeDir(path: string, options?: { recursive?: boolean }): Promise<void> {
      const { removeDir } = await import('@tauri-apps/plugin-fs');
      return removeDir(path, options);
    },
  };
}

// Dialogs
export function useDialogs() {
  return {
    async open(options?: { 
      multiple?: boolean; 
      directory?: boolean; 
      filters?: { name: string; extensions: string[] }[];
      defaultPath?: string;
    }) {
      const { open } = await import('@tauri-apps/plugin-dialog');
      return open(options);
    },
    async save(options?: { 
      filters?: { name: string; extensions: string[] }[];
      defaultPath?: string;
    }) {
      const { save } = await import('@tauri-apps/plugin-dialog');
      return save(options);
    },
    async message(message: string, options?: { title?: string; type?: 'info' | 'warning' | 'error'; kind?: 'info' | 'warning' | 'error' | 'question' }) {
      const { message } = await import('@tauri-apps/plugin-dialog');
      return message(message, options);
    },
    async confirm(message: string, options?: { title?: string; type?: 'info' | 'warning' | 'error' }) {
      const { confirm } = await import('@tauri-apps/plugin-dialog');
      return confirm(message, options);
    },
  };
}

// Shell commands
export function useShell() {
  return {
    async open(url: string): Promise<void> {
      const { open } = await import('@tauri-apps/plugin-opener');
      return open(url);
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

// OS info
export async function useOSInfo() {
  const { platform, version, arch, family, id } = await import('@tauri-apps/plugin-os-info');
  
  return {
    getPlatform: platform,
    getVersion: version,
    getArch: arch,
    getFamily: family,
    getId: id,
  };
}