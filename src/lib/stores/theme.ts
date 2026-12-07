// Theme Store - Manages application theme state
import { get, writable } from 'svelte/store';
import { browser } from '$app/environment';
import type { Theme } from '$lib/types';

const THEMES: Theme[] = ['system', 'light', 'dark'];
const STORAGE_KEY = 'ruas-theme';

function getSystemTheme(): 'light' | 'dark' {
  if (!browser) return 'dark';
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

export function resolveTheme(theme: Theme): 'light' | 'dark' {
  return theme === 'system' ? getSystemTheme() : theme;
}

function applyTheme(theme: Theme) {
  if (!browser) return;

  const resolved = resolveTheme(theme);
  const root = document.documentElement;

  root.dataset.theme = resolved === 'dark' ? 'ruas' : 'ruasLight';
  root.dataset.colorMode = resolved;

  document
    .querySelector('meta[name="theme-color"]')
    ?.setAttribute('content', resolved === 'dark' ? '#0e141c' : '#ffffff');
}

function readStoredTheme(): Theme {
  if (!browser) return 'system';

  try {
    const stored = localStorage.getItem(STORAGE_KEY) as Theme | null;
    return stored && THEMES.includes(stored) ? stored : 'system';
  } catch {
    return 'system';
  }
}

const store = writable<Theme>(readStoredTheme());
const systemPref = writable<'light' | 'dark'>(getSystemTheme());

/** Resolved OS colour scheme, kept in sync so accent colours can follow it. */
export const systemTheme = { subscribe: systemPref.subscribe };

if (browser) {
  store.subscribe(theme => {
    applyTheme(theme);

    try {
      localStorage.setItem(STORAGE_KEY, theme);
    } catch {
      // Storage can be unavailable; the theme still applies for this session.
    }
  });
}

let systemThemeQuery: MediaQueryList | null = null;

export const themeStore = {
  subscribe: store.subscribe,

  set: (theme: Theme) => {
    if (THEMES.includes(theme)) store.set(theme);
  },

  toggle: () => {
    const current = get(store);
    const nextIndex = (THEMES.indexOf(current) + 1) % THEMES.length;
    store.set(THEMES[nextIndex]);
  },

  init: () => {
    if (!browser || systemThemeQuery) return;

    systemThemeQuery = window.matchMedia('(prefers-color-scheme: dark)');
    systemThemeQuery.addEventListener('change', () => {
      systemPref.set(getSystemTheme());
      if (get(store) === 'system') applyTheme('system');
    });

    applyTheme(get(store));
  },

  getResolved: resolveTheme,
};
