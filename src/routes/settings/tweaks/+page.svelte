<!-- Tweaks Page: FastFlags, mods, multi-instance -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { launcherSettings } from '$lib/stores/settings';
  import { notifications } from '$lib/stores/notifications';
  import {
    applyMods,
    getFastFlags,
    getMods,
    restoreFastFlagsBackup,
    saveFastFlags,
    setFpsCap,
    setMultiInstance,
  } from '$lib/api';
  import type { FastFlagsState, ModsState } from '$lib/types';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import SettingsToggle from '$lib/components/settings/SettingsToggle.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';

  const FPS_PRESETS = [60, 120, 144, 240, 0];
  const FPS_FLAG = 'DFIntTaskSchedulerTargetFps';

  let isDesktop = $state(false);
  let loading = $state(true);
  let savingFlags = $state(false);
  let savingFps = $state(false);
  let applyingMods = $state(false);
  let flags = $state<FastFlagsState | null>(null);
  let flagsJson = $state('{}');
  let savedJson = $state('{}');
  let fpsCap = $state<number | null>(null);
  let fpsInput = $state('');
  let mods = $state<ModsState | null>(null);

  const flagsDirty = $derived(flagsJson !== savedJson);

  function describeError(err: unknown): string {
    return err instanceof Error ? err.message : typeof err === 'string' ? err : 'Unknown error';
  }

  function applyFlagsState(state: FastFlagsState) {
    flags = state;
    flagsJson = JSON.stringify(state.values, null, 2);
    savedJson = flagsJson;

    const raw = state.values[FPS_FLAG];
    const parsed = raw ? Number.parseInt(raw, 10) : NaN;
    fpsCap = Number.isFinite(parsed) && parsed > 0 ? parsed : null;
    fpsInput = fpsCap ? String(fpsCap) : '';
  }

  async function loadFlags() {
    try {
      applyFlagsState(await getFastFlags());
    } catch (err) {
      notifications.error('Could Not Read FastFlags', describeError(err));
    }
  }

  async function loadMods() {
    try {
      mods = await getMods();
    } catch (err) {
      notifications.error('Could Not Read Mods', describeError(err));
    }
  }

  async function load() {
    loading = true;
    try {
      await Promise.all([loadFlags(), loadMods()]);
    } finally {
      loading = false;
    }
  }

  async function handleSaveFlags() {
    let parsed: unknown;

    try {
      parsed = JSON.parse(flagsJson);
    } catch {
      notifications.error('Invalid JSON', 'ClientAppSettings.json must be a valid JSON object');
      return;
    }

    if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
      notifications.error('Invalid JSON', 'The file must contain a single JSON object');
      return;
    }

    const values: Record<string, string> = {};
    for (const [key, value] of Object.entries(parsed as Record<string, unknown>)) {
      if (value === null || value === undefined) continue;
      if (typeof value === 'object') {
        notifications.error('Unsupported Value', `"${key}" must be a string, number or boolean`);
        return;
      }
      values[key] = String(value);
    }

    savingFlags = true;
    try {
      applyFlagsState(await saveFastFlags(values));
      notifications.success('FastFlags Saved', 'Roblox applies them the next time it starts');
    } catch (err) {
      notifications.error('Could Not Save FastFlags', describeError(err));
    } finally {
      savingFlags = false;
    }
  }

  async function handleRestoreBackup() {
    try {
      applyFlagsState(await restoreFastFlagsBackup());
      notifications.success('Backup Restored', 'ClientAppSettings.json is back to its original contents');
    } catch (err) {
      notifications.error('Could Not Restore Backup', describeError(err));
    }
  }

  async function handleFps(value: number | null) {
    savingFps = true;
    try {
      applyFlagsState(await setFpsCap(value));
      notifications.success(
        'FPS Cap Updated',
        value ? `Roblox is capped at ${value} FPS on its next start` : 'The frame cap was removed'
      );
    } catch (err) {
      notifications.error('Could Not Set FPS Cap', describeError(err));
    } finally {
      savingFps = false;
    }
  }

  function handleFpsInputSubmit() {
    const parsed = Number.parseInt(fpsInput, 10);
    if (!Number.isFinite(parsed) || parsed < 1 || parsed > 1000) {
      notifications.error('Invalid FPS Cap', 'Enter a number between 1 and 1000');
      return;
    }
    void handleFps(parsed);
  }

  async function handleApplyMods() {
    applyingMods = true;
    try {
      const count = await applyMods();
      notifications.success(
        'Mods Applied',
        count === 0
          ? 'Every mod file in the content folder is already up to date'
          : `Copied ${count} file${count === 1 ? '' : 's'} into Roblox content/`
      );
      await loadMods();
    } catch (err) {
      notifications.error('Could Not Apply Mods', describeError(err));
    } finally {
      applyingMods = false;
    }
  }

  async function handleOpenModsFolder() {
    if (!mods) return;
    const { openPath } = await import('@tauri-apps/plugin-opener');
    await openPath(mods.modsDir);
  }

  async function handleMultiInstance(enabled: boolean) {
    try {
      await setMultiInstance(enabled);
      launcherSettings.update({ multiInstance: enabled });
      notifications.success(
        enabled ? 'Multi-instance Enabled' : 'Multi-instance Disabled',
        enabled
          ? 'You can now open several Roblox clients at the same time'
          : 'RuaS stopped holding the Roblox singleton lock'
      );
    } catch (err) {
      notifications.error('Could Not Change Multi-instance', describeError(err));
    }
  }

  function formatSize(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  onMount(() => {
    isDesktop = '__TAURI_INTERNALS__' in window;
    if (isDesktop) void load();
    else loading = false;
  });
</script>

<div class="space-y-8 animate-fade-in">
  {#if !isDesktop}
    <Card padding="md" class="bg-warning/5 border-warning/20">
      <div class="flex items-start gap-3">
        <Icon name="alert-triangle" class="w-5 h-5 text-warning flex-shrink-0 mt-0.5" />
        <p class="text-sm text-base-content/70">
          Tweaks need the desktop app. FastFlags, mods and multi-instance all touch files and Windows
          objects, which a browser tab cannot do.
        </p>
      </div>
    </Card>
  {:else if loading}
    <Card padding="lg" class="text-center">
      <p class="text-sm text-base-content/70">Reading your Roblox client…</p>
    </Card>
  {:else}
    <SettingsSection
      title="Performance"
      icon="zap"
      description="Cap the frame rate through Roblox's own fast flags"
    >
      <div class="space-y-4">
        <div class="flex flex-wrap gap-2" role="group" aria-label="FPS cap presets">
          {#each FPS_PRESETS as preset (preset)}
            <Button
              variant={fpsCap === (preset || null) ? 'primary' : 'outline'}
              size="sm"
              onclick={() => handleFps(preset === 0 ? null : preset)}
              disabled={savingFps || !flags?.path}
            >
              {preset === 0 ? 'Unlimited' : `${preset} FPS`}
            </Button>
          {/each}
        </div>

        <div>
          <label class="font-medium text-base-content block mb-1" for="fps-cap">
            Custom FPS cap
          </label>
          <p class="text-sm text-base-content/70 mb-2">
            Written as <span class="font-mono text-xs">{FPS_FLAG}</span>. Roblox reads it at startup.
          </p>
          <div class="flex flex-col sm:flex-row gap-2">
            <Input
              id="fps-cap"
              type="number"
              placeholder={fpsCap ? String(fpsCap) : 'e.g. 165'}
              value={fpsInput}
              onChange={value => (fpsInput = value)}
              class="flex-1 min-w-0"
            />
            <Button
              variant="secondary"
              size="md"
              leftIcon="check"
              onclick={handleFpsInputSubmit}
              disabled={savingFps || !fpsInput || !flags?.path}
              loading={savingFps}
            >
              Apply
            </Button>
          </div>
        </div>

        {#if !flags?.path}
          <Card padding="sm" class="bg-warning/5 border-warning/20">
            <div class="flex items-center gap-3">
              <Icon name="alert-triangle" class="w-5 h-5 text-warning flex-shrink-0" />
              <span class="text-sm text-base-content/70">
                Roblox was not found, so there is no client settings file to write to.
              </span>
            </div>
          </Card>
        {/if}
      </div>
    </SettingsSection>

    <SettingsSection
      title="FastFlags"
      icon="sliders"
      description="Edit ClientAppSettings.json directly — advanced flags apply to every launch"
    >
      <div class="space-y-3">
        <div class="flex flex-wrap items-center gap-2">
          {#if flags?.path}
            <Badge variant="neutral" size="sm">ClientAppSettings.json</Badge>
            {#if flags.version}
              <Badge variant="success" size="sm">{flags.version}</Badge>
            {/if}
            <span class="text-xs text-base-content/60 font-mono truncate max-w-full">{flags.path}</span>
          {:else}
            <Badge variant="warning" size="sm">No settings file yet</Badge>
          {/if}
        </div>

        {#if flags?.lastLaunchFailed}
          <Card padding="sm" class="bg-error/5 border-error/20">
            <div class="flex flex-col sm:flex-row sm:items-center gap-3">
              <div class="flex items-start gap-3 flex-1">
                <Icon name="alert-triangle" class="w-5 h-5 text-error flex-shrink-0 mt-0.5" />
                <div>
                  <p class="font-medium text-base-content">Roblox did not start after the last change</p>
                  <p class="text-sm text-base-content/70 mt-1">
                    A fast flag may be incompatible with this client version. Restore the original file
                    if the game still fails to open.
                  </p>
                </div>
              </div>
              <Button
                variant="danger"
                size="sm"
                leftIcon="refresh-cw"
                onclick={handleRestoreBackup}
                disabled={!flags?.backupPath}
              >
                Restore Backup
              </Button>
            </div>
          </Card>
        {/if}

        <label class="sr-only" for="fastflags-json">ClientAppSettings.json contents</label>
        <textarea
          id="fastflags-json"
          class="textarea textarea-bordered w-full font-mono text-sm h-64"
          spellcheck="false"
          placeholder={'{\n  "DFIntTaskSchedulerTargetFps": "240"\n}'}
          bind:value={flagsJson}
          disabled={!flags?.path}
        ></textarea>

        <div class="flex flex-wrap items-center gap-2">
          <Button
            variant="primary"
            size="sm"
            leftIcon="save"
            onclick={handleSaveFlags}
            disabled={savingFlags || !flagsDirty || !flags?.path}
            loading={savingFlags}
          >
            Save Flags
          </Button>
          <Button
            variant="secondary"
            size="sm"
            leftIcon="refresh-cw"
            onclick={loadFlags}
            disabled={savingFlags}
          >
            Reload
          </Button>
          <Button
            variant="ghost"
            size="sm"
            leftIcon="archive"
            onclick={handleRestoreBackup}
            disabled={savingFlags || !flags?.backupPath}
          >
            Restore Backup
          </Button>
          {#if flagsDirty}
            <span class="text-xs text-base-content/60">Unsaved changes</span>
          {/if}
        </div>

        <p class="text-xs text-base-content/60">
          RuaS keeps the first original file as <span class="font-mono">ClientAppSettings.backup.json</span>
          before writing, and re-applies the saved flags automatically when Roblox updates to a new
          <span class="font-mono">version-*</span> folder. The backup always stays at the original contents.
        </p>
      </div>
    </SettingsSection>

    <SettingsSection
      title="Mods"
      icon="folder"
      description="Files in RuaS's mods folder are copied into Roblox content/ before every launch"
    >
      <div class="space-y-3">
        <div class="flex flex-wrap items-center gap-2">
          <Button
            variant="secondary"
            size="sm"
            leftIcon="folder-open"
            onclick={handleOpenModsFolder}
            disabled={!mods}
          >
            Open Mods Folder
          </Button>
          <Button
            variant="primary"
            size="sm"
            leftIcon="download"
            onclick={handleApplyMods}
            disabled={applyingMods || !mods?.contentDir}
            loading={applyingMods}
          >
            Apply Now
          </Button>
        </div>

        {#if mods}
          <p class="text-xs text-base-content/60 font-mono break-all">{mods.modsDir}</p>

          {#if mods.files.length === 0}
            <Card padding="sm">
              <p class="text-sm text-base-content/70">
                The mods folder is empty. Drop replacement files in it — the paths inside the folder
                mirror Roblox's <span class="font-mono">content/</span> directory.
              </p>
            </Card>
          {:else}
            <ul class="divide-y divide-base-300 rounded-xl border border-base-300" role="list">
              {#each mods.files as file (file.name)}
                <li class="flex items-center justify-between gap-3 px-3 py-2">
                  <span class="text-sm font-mono text-base-content/80 truncate">{file.name}</span>
                  <span class="text-xs text-base-content/50 shrink-0">{formatSize(file.size)}</span>
                </li>
              {/each}
            </ul>
          {/if}

          {#if !mods.contentDir}
            <p class="text-xs text-warning">
              Roblox content folder not found — install Roblox and detect it on the General page.
            </p>
          {/if}
        {/if}
      </div>
    </SettingsSection>

    <SettingsSection
      title="Multi-instance"
      icon="users"
      description="Open several Roblox clients at once, like Bloxstrap's multi-instance mode"
    >
      <div class="space-y-4">
        <SettingsToggle
          label="Allow multiple Roblox clients"
          description="RuaS holds Roblox's singleton lock itself, so new clients do not close themselves. Takes effect for clients started after enabling."
          checked={$launcherSettings.multiInstance}
          onChange={handleMultiInstance}
        />

        <Card padding="sm" class="bg-info/5 border-info/20">
          <div class="flex items-start gap-3">
            <Icon name="info" class="w-5 h-5 text-info flex-shrink-0 mt-0.5" />
            <p class="text-sm text-base-content/70">
              If Roblox is already running when you enable this, close every client once so RuaS can
              take the lock.
            </p>
          </div>
        </Card>
      </div>
    </SettingsSection>
  {/if}
</div>
