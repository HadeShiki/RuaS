/* RuaS Validation Utilities */

import type { LaunchRequest, UpdaterConfig, UiConfig, AdvancedConfig, LauncherConfig } from '$lib/types';

export interface ValidationResult {
  valid: boolean;
  errors: Record<string, string>;
}

export function createValidationResult(valid: boolean, errors: Record<string, string> = {}): ValidationResult {
  return { valid, errors };
}

export function validateLaunchRequest(request: LaunchRequest): ValidationResult {
  const errors: Record<string, string> = {};
  
  if (!request.placeId || request.placeId <= 0) {
    errors.placeId = 'Place ID is required and must be a positive number';
  } else if (request.placeId > 9007199254740991) {
    errors.placeId = 'Place ID exceeds maximum safe integer';
  }
  
  if (request.jobId && !/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(request.jobId)) {
    errors.jobId = 'Job ID must be a valid UUID';
  }
  
  if (request.gameInstanceId && request.gameInstanceId.length > 100) {
    errors.gameInstanceId = 'Game Instance ID is too long';
  }
  
  if (request.launchData && request.launchData.length > 1000) {
    errors.launchData = 'Launch data is too long (max 1000 characters)';
  }
  
  if (request.customArgs.some(arg => arg.length > 200)) {
    errors.customArgs = 'Custom arguments must be less than 200 characters each';
  }
  
  return createValidationResult(Object.keys(errors).length === 0, errors);
}

export function validateLauncherConfig(config: Partial<LauncherConfig>): ValidationResult {
  const errors: Record<string, string> = {};
  
  if (config.robloxPath !== undefined && config.robloxPath !== null && config.robloxPath.trim() === '') {
    errors.robloxPath = 'Roblox path cannot be empty';
  }
  
  if (config.launchArgs && config.launchArgs.some(arg => arg.length > 200)) {
    errors.launchArgs = 'Launch arguments must be less than 200 characters each';
  }
  
  if (config.customClient !== undefined && config.customClient !== null && config.customClient.trim() === '') {
    errors.customClient = 'Custom client path cannot be empty';
  }
  
  return createValidationResult(Object.keys(errors).length === 0, errors);
}

export function validateUpdaterConfig(config: Partial<UpdaterConfig>): ValidationResult {
  const errors: Record<string, string> = {};
  
  if (config.checkIntervalHours !== undefined) {
    if (config.checkIntervalHours < 1) {
      errors.checkIntervalHours = 'Check interval must be at least 1 hour';
    } else if (config.checkIntervalHours > 168) {
      errors.checkIntervalHours = 'Check interval cannot exceed 168 hours (1 week)';
    }
  }
  
  if (config.channel !== undefined && !['stable', 'beta', 'nightly'].includes(config.channel)) {
    errors.channel = 'Invalid update channel';
  }
  
  if (config.githubRepo !== undefined && config.githubRepo.trim() === '') {
    errors.githubRepo = 'GitHub repository cannot be empty';
  }
  
  if (config.githubRepo !== undefined && !/^[a-zA-Z0-9_.-]+\/[a-zA-Z0-9_.-]+$/.test(config.githubRepo)) {
    errors.githubRepo = 'GitHub repository must be in format "owner/repo"';
  }
  
  return createValidationResult(Object.keys(errors).length === 0, errors);
}

export function validateUiConfig(config: Partial<UiConfig>): ValidationResult {
  const errors: Record<string, string> = {};
  
  if (config.theme !== undefined && !['system', 'light', 'dark'].includes(config.theme)) {
    errors.theme = 'Invalid theme';
  }
  
  if (config.accentColor !== undefined) {
    if (!/^#[0-9a-fA-F]{6}$/.test(config.accentColor)) {
      errors.accentColor = 'Accent color must be a valid hex color (e.g., #2a7fff)';
    }
  }
  
  if (config.language !== undefined && config.language.trim() === '') {
    errors.language = 'Language cannot be empty';
  }
  
  return createValidationResult(Object.keys(errors).length === 0, errors);
}

export function validateAdvancedConfig(config: Partial<AdvancedConfig>): ValidationResult {
  const errors: Record<string, string> = {};
  
  if (config.logLevel !== undefined && !['trace', 'debug', 'info', 'warn', 'error'].includes(config.logLevel)) {
    errors.logLevel = 'Invalid log level';
  }
  
  if (config.customCss !== undefined && config.customCss.length > 10000) {
    errors.customCss = 'Custom CSS is too long (max 10,000 characters)';
  }
  
  return createValidationResult(Object.keys(errors).length === 0, errors);
}

export function validateSettingsExport(exported: unknown): ValidationResult {
  const errors: Record<string, string> = {};
  
  if (!exported || typeof exported !== 'object') {
    return createValidationResult(false, { root: 'Invalid settings format' });
  }
  
  const obj = exported as Record<string, unknown>;
  
  if (!obj.launcher) errors.launcher = 'Missing launcher config';
  if (!obj.updater) errors.updater = 'Missing updater config';
  if (!obj.ui) errors.ui = 'Missing UI config';
  if (!obj.advanced) errors.advanced = 'Missing advanced config';
  
  if (obj.launcher) {
    const launcherResult = validateLauncherConfig(obj.launcher as LauncherConfig);
    Object.assign(errors, launcherResult.errors);
  }
  
  if (obj.updater) {
    const updaterResult = validateUpdaterConfig(obj.updater as UpdaterConfig);
    Object.assign(errors, updaterResult.errors);
  }
  
  if (obj.ui) {
    const uiResult = validateUiConfig(obj.ui as UiConfig);
    Object.assign(errors, uiResult.errors);
  }
  
  if (obj.advanced) {
    const advancedResult = validateAdvancedConfig(obj.advanced as AdvancedConfig);
    Object.assign(errors, advancedResult.errors);
  }
  
  return createValidationResult(Object.keys(errors).length === 0, errors);
}

export function sanitizeInput(input: string): string {
  return input
    .replace(/[<>]/g, '')
    .replace(/javascript:/gi, '')
    .replace(/on\w+=/gi, '')
    .trim();
}

export function sanitizePath(path: string): string {
  return path
    .replace(/\.\./g, '')
    .replace(/[<>:"|?*]/g, '')
    .trim();
}