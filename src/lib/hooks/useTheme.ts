// Theme Hook
import { themeStore } from '$lib/stores/theme';
import type { UseThemeReturn, Theme } from '$lib/types';

export function useTheme(): UseThemeReturn {
  return {
    get theme() {
      let t: Theme = 'system';
      themeStore.subscribe(v => { t = v; })();
      return t;
    },
    get resolvedTheme() {
      let t: 'light' | 'dark' = 'dark';
      themeStore.subscribe(v => { t = themeStore.getResolved(v); })();
      return t;
    },
    get accentColor() {
      let c = '#2a7fff';
      // This would come from settings store in a real implementation
      return c;
    },
    setTheme: (theme: Theme) => themeStore.set(theme),
    setAccentColor: (color: string) => {
      // Would update settings store
      document.documentElement.style.setProperty('--color-brand-500', color);
    },
    toggleAnimations: (enabled: boolean) => {
      document.documentElement.dataset.animations = enabled ? 'true' : 'false';
    },
    toggleReducedMotion: (enabled: boolean) => {
      document.documentElement.dataset.reducedMotion = enabled ? 'true' : 'false';
    },
    toggleCompactMode: (enabled: boolean) => {
      document.documentElement.dataset.compact = enabled ? 'true' : 'false';
    },
  };
}

// Reactive versions
export function useResolvedTheme() {
  return { 
    subscribe: (callback: (value: 'light' | 'dark') => void) => {
      let current: 'light' | 'dark' = 'dark';
      themeStore.subscribe(t => {
        current = themeStore.getResolved(t);
        callback(current);
      });
      return () => {};
    }
  };
}