export const APP_NAME = 'RuaS';
export const APP_VERSION = '0.1.0';
export const AUTHOR = 'Lunar';
export const GITHUB_REPO = 'lunar/ruas';

export const PROTOCOL_SCHEMES = ['roblox-player', 'roblox'];

export const UPDATE_CHANNELS = ['stable', 'beta', 'nightly'] as const;

export const THEMES = ['system', 'light', 'dark'] as const;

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