// Theme Store - Manages application theme state
import { browser } from '$app/environment';
import { persisted } from 'svelte-local-storage-store';
import type { Theme } from '$lib/types';

const THEMES: Theme[] = ['system', 'light', 'dark'];

function getSystemTheme(): 'light' | 'dark' {
  if (!browser) return 'dark';
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

function applyTheme(theme: Theme) {
  if (!browser) return;
  
  const root = document.documentElement;
  const resolved = theme === 'system' ? getSystemTheme() : theme;
  
  root.dataset.theme = resolved === 'dark' ? 'ruas' : 'ruasLight';
  
  // Update meta theme-color for mobile browsers
  const metaThemeColor = document.querySelector('meta[name="theme-color"]');
  if (metaThemeColor) {
    metaThemeColor.setAttribute('content', resolved === 'dark' ? '#0e141c' : '#ffffff');
  }
}

function createThemeStore() {
  const { subscribe, set, update } = persisted<Theme>('ruas-theme', 'system', {
    serializer: {
      parse: (v) => v as Theme,
      stringify: (v) => v,
    },
  });

  let mediaQueryListener: MediaQueryList | null = null;

  return {
    subscribe,
    set: (theme: Theme) => {
      if (!THEMES.includes(theme)) return;
      set(theme);
      applyTheme(theme);
    },
    toggle: () => {
      update(current => {
        const index = THEMES.indexOf(current);
        const next = THEMES[(index + 1) % THEMES.length];
        applyTheme(next);
        return next;
      });
    },
    init: () => {
      if (!browser) return;
      
      // Apply stored theme on init
      const stored = localStorage.getItem('ruas-theme') as Theme | null;
      const theme = stored && THEMES.includes(stored) ? stored : 'system';
      applyTheme(theme);

      // Listen for system theme changes
      if (!mediaQueryListener) {
        mediaQueryListener = window.matchMedia('(prefers-color-scheme: dark)');
        mediaQueryListener.addEventListener('change', () => {
          update(current => {
            if (current === 'system') {
              applyTheme('system');
            }
            return current;
          });
        });
      }
    },
    getResolved: (theme: Theme): 'light' | 'dark' => {
      return theme === 'system' ? getSystemTheme() : theme;
    },
  };
}

export const themeStore = createThemeStore();