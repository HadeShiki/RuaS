export const APP_NAME = 'RuaS';
export const APP_VERSION = '0.1.0';
export const AUTHOR = 'Lunar';
export const GITHUB_REPO = 'lunar/ruas';

export const PROTOCOL_SCHEMES = ['roblox-player', 'roblox'];

export const MAX_LOG_FILES = 5;
export const MAX_LOG_FILE_SIZE = 10 * 1024 * 1024; // 10MB

export const STORE_KEY = 'settings.json';
export const CONFIG_KEY = 'config';

export const DEFAULT_LAUNCH_ARGS: string[] = [];
export const DEFAULT_CHECK_INTERVAL_HOURS = 4;

export const ICON_SIZES = {
  sm: 'w-3 h-3',
  md: 'w-4 h-4',
  lg: 'w-5 h-5',
  xl: 'w-6 h-6',
} as const;

export const BUTTON_VARIANTS = ['primary', 'secondary', 'outline', 'ghost', 'danger'] as const;

export const PROGRESS_VARIANTS = ['default', 'success', 'warning', 'error'] as const;

export const THEMES = [
  { id: 'system', label: 'System', icon: 'monitor', description: 'Match system preference' },
  { id: 'light', label: 'Light', icon: 'sun', description: 'Always use light theme' },
  { id: 'dark', label: 'Dark', icon: 'moon', description: 'Always use dark theme' },
] as const;

export const UPDATE_CHANNELS = [
  { id: 'stable', label: 'Stable', description: 'Stable releases only' },
  { id: 'beta', label: 'Beta', description: 'Early access to new features' },
  { id: 'nightly', label: 'Nightly', description: 'Bleeding edge builds' },
] as const;

export const LOG_LEVELS = [
  { id: 'trace', label: 'Trace' },
  { id: 'debug', label: 'Debug' },
  { id: 'info', label: 'Info' },
  { id: 'warn', label: 'Warn' },
  { id: 'error', label: 'Error' },
] as const;

export const ACCENT_COLORS = [
  { name: 'Sky', value: '#38bdf8' },
  { name: 'Blue', value: '#2563eb' },
  { name: 'Ice', value: '#7dd3fc' },
  { name: 'Deep', value: '#1d4ed8' },
  { name: 'Cyan', value: '#06b6d4' },
] as const;

export const SUPPORTED_LANGUAGES = [
  { code: 'en', name: 'English' },
  { code: 'es', name: 'Español' },
  { code: 'fr', name: 'Français' },
  { code: 'de', name: 'Deutsch' },
  { code: 'ja', name: '日本語' },
  { code: 'ko', name: '한국어' },
  { code: 'zh-CN', name: '中文 (简体)' },
  { code: 'zh-TW', name: '中文 (繁體)' },
  { code: 'pt-BR', name: 'Português (Brasil)' },
  { code: 'ru', name: 'Русский' },
  { code: 'tr', name: 'Türkçe' },
  { code: 'pl', name: 'Polski' },
  { code: 'it', name: 'Italiano' },
] as const;
