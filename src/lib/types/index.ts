/* RuaS Frontend Type Definitions */

import type { Snippet } from 'svelte';

// ===========================================
// CORE TYPES
// ===========================================

export interface AppInfo {
  name: string;
  version: string;
  author: string;
  githubRepo: string;
  protocolScheme: string;
}

// ===========================================
// LAUNCHER TYPES
// ===========================================

export interface LaunchRequest {
  placeId: number;
  jobId?: string;
  gameInstanceId?: string;
  isPlayTogether: boolean;
  launchData?: string;
  customArgs: string[];
}

export interface LaunchResponse {
  success: boolean;
  pid?: number;
  placeId: number;
  error?: string;
}

export interface RobloxProcessInfo {
  pid: number;
  placeId?: number;
  startedAt: string;
  executablePath: string;
}

export interface LauncherConfig {
  robloxPath?: string;
  autoDetect: boolean;
  launchArgs: string[];
  killExisting: boolean;
  waitForExit: boolean;
  customClient?: string;
  multiInstance: boolean;
}

export interface FastFlagsState {
  path: string | null;
  values: Record<string, string>;
  backupPath: string | null;
  version: string | null;
  snapshotVersion: string | null;
  lastLaunchFailed: boolean;
}

export interface DiagnosticsReport {
  appVersion: string;
  os: string;
  arch: string;
  robloxPath: string | null;
  robloxVersion: string | null;
  fastflagsPath: string | null;
  fastflagCount: number;
  backupPath: string | null;
  lastLaunchFailed: boolean;
  modsDir: string;
  modCount: number;
  contentDir: string | null;
  multiInstance: boolean;
  multiInstanceActive: boolean;
  protocolHandler: boolean;
  configDir: string | null;
  logDir: string | null;
}

export interface ModFileInfo {
  name: string;
  size: number;
}

export interface ModsState {
  modsDir: string;
  contentDir: string | null;
  files: ModFileInfo[];
}

export interface GameServer {
  id?: string;
  jobId?: string;
  name?: string;
  playing?: number;
  maxPlayers?: number;
  ping?: number;
  fps?: number;
  version?: string;
}

export interface GameInfo {
  placeId: number;
  name: string;
  description?: string;
  creatorName: string;
  creatorId: number;
  thumbnailUrl?: string;
  playing: number;
  visits: number;
  favorites: number;
  created: string;
  updated: string;
  genre?: string;
  isPlayable: boolean;
}

export type GameCardData = Partial<GameInfo> & Pick<GameInfo, 'placeId' | 'name'>;

// ===========================================
// UPDATER TYPES
// ===========================================

export type UpdateChannel = 'stable' | 'beta' | 'nightly';

export interface UpdaterConfig {
  enabled: boolean;
  checkIntervalHours: number;
  autoDownload: boolean;
  autoInstall: boolean;
  channel: UpdateChannel;
  githubRepo: string;
}

export interface UpdateInfo {
  available: boolean;
  currentVersion: string;
  latestVersion?: string;
  releaseName?: string;
  changelog?: string;
  downloadUrl?: string;
  publishedAt?: string;
}

export interface DownloadProgress {
  progress: number; // 0-1
  downloaded: number;
  total: number;
}

export interface ReleaseAsset {
  name: string;
  size: number;
  downloadCount: number;
  browserDownloadUrl: string;
  contentType: string;
}

export interface Release {
  tagName: string;
  name: string;
  body: string;
  draft: boolean;
  prerelease: boolean;
  publishedAt: string;
  htmlUrl: string;
  assets: ReleaseAsset[];
}

// ===========================================
// SETTINGS TYPES
// ===========================================

export type Theme = 'system' | 'light' | 'dark';
export type LogLevel = 'trace' | 'debug' | 'info' | 'warn' | 'error';

export interface UiConfig {
  theme: Theme;
  accentColor: string;
  animationsEnabled: boolean;
  reducedMotion: boolean;
  compactMode: boolean;
  language: string;
  startMinimized: boolean;
  minimizeToTray: boolean;
}

export interface AdvancedConfig {
  logLevel: LogLevel;
  debugMode: boolean;
  telemetryEnabled: boolean;
  hardwareAcceleration: boolean;
  customCss?: string;
  experimentalFeatures: boolean;
}

export interface SettingsExport {
  launcher: LauncherConfig;
  updater: UpdaterConfig;
  ui: UiConfig;
  advanced: AdvancedConfig;
}

// ===========================================
// UI STATE TYPES
// ===========================================

export interface Toast {
  id: string;
  type: 'info' | 'success' | 'warning' | 'error';
  title: string;
  message?: string;
  duration?: number;
  action?: {
    label: string;
    onClick: () => void;
  };
}

export interface ModalState {
  isOpen: boolean;
  type?: string;
  data?: unknown;
}

export interface SidebarState {
  isOpen: boolean;
  activeSection: string;
}

export interface ThemeState {
  theme: Theme;
  resolvedTheme: 'light' | 'dark';
  accentColor: string;
  animationsEnabled: boolean;
  reducedMotion: boolean;
  compactMode: boolean;
}

export interface NotificationState {
  toasts: Toast[];
  permission: NotificationPermission;
}

// ===========================================
// API RESPONSE TYPES
// ===========================================

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}

export interface PaginatedResponse<T> {
  items: T[];
  total: number;
  page: number;
  pageSize: number;
  hasMore: boolean;
}

// ===========================================
// EVENT TYPES (from backend)
// ===========================================

export interface AppEvent {
  event: string;
  payload: unknown;
}

export interface LauncherEvent {
  type: 'GameLaunchRequested' | 'GameLaunched' | 'GameLaunchFailed' | 'GameClosed' | 'RobloxDetected' | 'RobloxNotFound';
  data: {
    placeId?: number;
    pid?: number;
    error?: string;
    path?: string;
    exitCode?: number;
  };
}

export interface UpdaterEvent {
  type: 'CheckStarted' | 'UpdateAvailable' | 'UpdateNotAvailable' | 'DownloadProgress' | 'DownloadComplete' | 'DownloadFailed' | 'InstallStarted' | 'InstallComplete' | 'InstallFailed' | 'CheckFailed';
  data: {
    version?: string;
    changelog?: string;
    downloadUrl?: string;
    progress?: number;
    downloaded?: number;
    total?: number;
    path?: string;
    error?: string;
    currentVersion?: string;
  };
}

export interface SettingsEvent {
  type: 'Changed' | 'Reset' | 'Migrated';
  data: {
    key?: string;
    value?: unknown;
    fromVersion?: string;
    toVersion?: string;
  };
}

export interface SystemEvent {
  type: 'Startup' | 'Shutdown' | 'WindowFocusChanged' | 'ThemeChanged' | 'LanguageChanged';
  data: {
    focused?: boolean;
    theme?: string;
    language?: string;
  };
}

// ===========================================
// COMPONENT PROP TYPES
// ===========================================

export interface BaseComponentProps {
  class?: string;
  id?: string;
  style?: string;
  'data-testid'?: string;
}

export interface ButtonProps extends BaseComponentProps {
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger' | 'outline';
  size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl';
  disabled?: boolean;
  loading?: boolean;
  fullWidth?: boolean;
  leftIcon?: string;
  rightIcon?: string;
  onclick?: (event: MouseEvent) => void;
  type?: 'button' | 'submit' | 'reset';
  'aria-label'?: string;
  children?: Snippet;
}

export interface InputProps extends BaseComponentProps {
  type?: 'text' | 'password' | 'email' | 'number' | 'url' | 'search' | 'color' | 'tel';
  placeholder?: string;
  value?: string;
  disabled?: boolean;
  required?: boolean;
  readonly?: boolean;
  error?: boolean;
  success?: boolean;
  leftIcon?: string;
  rightIcon?: string;
  onChange?: (value: string) => void;
  onBlur?: () => void;
  onFocus?: () => void;
  onKeyDown?: (event: KeyboardEvent) => void;
}

export interface CardProps extends BaseComponentProps {
  variant?: 'default' | 'interactive' | 'elevated';
  padding?: 'none' | 'sm' | 'md' | 'lg';
  onclick?: () => void;
  tilt?: boolean;
  children?: Snippet;
}

export interface BadgeProps extends BaseComponentProps {
  variant?: 'primary' | 'success' | 'warning' | 'error' | 'neutral';
  size?: 'sm' | 'md' | 'lg';
  dot?: boolean;
  children?: Snippet;
}

export interface AvatarProps extends BaseComponentProps {
  src?: string;
  alt?: string;
  name?: string;
  size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl';
  status?: 'online' | 'offline' | 'busy' | 'away';
  shape?: 'circle' | 'square';
}

export interface ToastProps extends BaseComponentProps {
  type: 'info' | 'success' | 'warning' | 'error';
  title: string;
  message?: string;
  duration?: number;
  onClose?: () => void;
  action?: {
    label: string;
    onClick: () => void;
  };
}

export interface ModalProps extends BaseComponentProps {
  isOpen: boolean;
  onClose?: () => void;
  title?: string;
  description?: string;
  size?: 'sm' | 'md' | 'lg' | 'xl' | 'full';
  closeOnOverlayClick?: boolean;
  closeOnEscape?: boolean;
  children?: Snippet;
}

export interface DropdownProps extends BaseComponentProps {
  trigger: HTMLElement | null;
  items: DropdownItem[];
  position?: 'bottom' | 'top' | 'left' | 'right';
  align?: 'start' | 'center' | 'end';
  onSelect?: (item: DropdownItem) => void;
}

export interface DropdownItem {
  label: string;
  value: string;
  icon?: string;
  disabled?: boolean;
  danger?: boolean;
  divider?: boolean;
  subItems?: DropdownItem[];
}

export interface TabsProps extends BaseComponentProps {
  tabs: Tab[];
  activeTab: string;
  onChange: (tabId: string) => void;
  variant?: 'line' | 'enclosed' | 'soft';
}

export interface Tab {
  id: string;
  label: string;
  icon?: string;
  disabled?: boolean;
  badge?: string | number;
}

export interface SidebarProps extends BaseComponentProps {
  isOpen: boolean;
  onClose: () => void;
  sections: SidebarSection[];
  activeSection: string;
  onSectionChange: (sectionId: string) => void;
}

export interface SidebarSection {
  id: string;
  label: string;
  icon: string;
  badge?: string | number;
  disabled?: boolean;
  children?: SidebarItem[];
}

export interface SidebarItem {
  id: string;
  label: string;
  icon?: string;
  badge?: string | number;
  disabled?: boolean;
}

export interface TableProps<T> extends BaseComponentProps {
  columns: TableColumn<T>[];
  data: T[];
  keyExtractor: (item: T) => string;
  onRowClick?: (item: T) => void;
  selectable?: boolean;
  selectedKeys?: Set<string>;
  onSelectionChange?: (keys: Set<string>) => void;
  loading?: boolean;
  emptyMessage?: string;
}

export interface TableColumn<T> {
  key: string;
  header: string;
  width?: string;
  align?: 'left' | 'center' | 'right';
  render?: (item: T, value: unknown) => string | HTMLElement;
  sortable?: boolean;
}

export interface ProgressProps extends BaseComponentProps {
  value?: number; // 0-100
  max?: number;
  variant?: 'default' | 'success' | 'warning' | 'error';
  size?: 'sm' | 'md' | 'lg';
  showLabel?: boolean;
  label?: string;
  indeterminate?: boolean;
}

export interface TooltipProps extends BaseComponentProps {
  content: string;
  position?: 'top' | 'bottom' | 'left' | 'right';
  offset?: number;
  delay?: number;
}

export interface AccordionProps extends BaseComponentProps {
  items: AccordionItem[];
  allowMultiple?: boolean;
  defaultOpen?: string[];
  onChange?: (openKeys: string[]) => void;
}

export interface AccordionItem {
  id: string;
  title: string;
  content: string | HTMLElement;
  icon?: string;
  disabled?: boolean;
}

export interface SelectProps extends BaseComponentProps {
  options: SelectOption[];
  value?: string;
  placeholder?: string;
  disabled?: boolean;
  required?: boolean;
  error?: boolean;
  searchable?: boolean;
  clearable?: boolean;
  labelledby?: string;
  describedby?: string;
  onChange?: (value: string) => void;
}

export interface SelectOption {
  value: string;
  label: string;
  icon?: string;
  disabled?: boolean;
  group?: string;
  divider?: boolean;
}


export interface KeybindProps extends BaseComponentProps {
  value?: string;
  onChange: (value: string) => void;
  disabled?: boolean;
  placeholder?: string;
  allowedKeys?: string[];
}

// ===========================================
// HOOK RETURN TYPES
// ===========================================

export interface UseTauriReturn {
  invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T>;
  listen: <T>(event: string, handler: (event: T) => void) => Promise<() => void>;
  emit: (event: string, payload?: unknown) => Promise<void>;
}

export interface UseSettingsReturn {
  config: SettingsExport | null;
  loading: boolean;
  error: Error | null;
  updateLauncher: (config: Partial<LauncherConfig>) => void;
  updateUpdater: (config: Partial<UpdaterConfig>) => void;
  updateUi: (config: Partial<UiConfig>) => void;
  updateAdvanced: (config: Partial<AdvancedConfig>) => void;
  reset: () => void;
  export: () => string;
  import: (json: string) => boolean;
}

export interface UseLauncherReturn {
  launchGame: (request: LaunchRequest) => Promise<LaunchResponse>;
  launchFromUrl: (url: string) => Promise<LaunchResponse>;
  getProcesses: () => Promise<RobloxProcessInfo[]>;
  killProcess: (pid: number) => Promise<boolean>;
  killAll: () => Promise<number>;
  detectRoblox: () => Promise<string | null>;
  getRobloxPath: () => Promise<string | null>;
  setRobloxPath: (path: string) => Promise<void>;
}

export interface UseUpdaterReturn {
  checkUpdates: () => Promise<UpdateInfo>;
  downloadUpdate: (url: string) => Promise<string>;
  installUpdate: (path: string) => Promise<void>;
  updateConfig: (config: Partial<UpdaterConfig>) => Promise<void>;
  config: UpdaterConfig | null;
  loading: boolean;
  error: Error | null;
}

export interface UseThemeReturn {
  theme: Theme;
  resolvedTheme: 'light' | 'dark';
  accentColor: string;
  setTheme: (theme: Theme) => void;
  setAccentColor: (color: string) => void;
  toggleAnimations: (enabled: boolean) => void;
  toggleReducedMotion: (enabled: boolean) => void;
  toggleCompactMode: (enabled: boolean) => void;
}
