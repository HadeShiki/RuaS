<!-- General Settings Page -->
<script lang="ts">
  import { launcherSettings, updaterSettings, uiSettings } from '$lib/stores/settings';
  import { launcherStore, robloxPath } from '$lib/stores/launcher';
  import { notifications } from '$lib/stores/notifications';
  import { isProtocolHandlerRegistered, setProtocolHandler } from '$lib/api';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import SettingsToggle from '$lib/components/settings/SettingsToggle.svelte';
  import SettingsSelect from '$lib/components/settings/SettingsSelect.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import { onMount } from 'svelte';

  let detectingRoblox = $state(false);
  let launchArgsText = $state('');
  let isDesktop = $state(false);
  let protocolRegistered = $state(false);
  let protocolUpdating = $state(false);

  $effect(() => {
    launchArgsText = $launcherSettings.launchArgs.join(' ');
  });

  async function handleDetectRoblox() {
    detectingRoblox = true;
    try {
      const path = await launcherStore.detectRoblox();
      if (path) {
        notifications.success('Detection Complete', 'Roblox path has been detected');
      } else {
        notifications.warning('Not Found', 'Could not find a Roblox installation');
      }
    } finally {
      detectingRoblox = false;
    }
  }

  async function handleOpenRobloxFolder() {
    if (!$robloxPath) return;
    const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
    await revealItemInDir($robloxPath);
  }

  function handleLaunchArgsChange(value: string) {
    launchArgsText = value;
    launcherSettings.update({
      launchArgs: value.split(/\s+/).map(arg => arg.trim()).filter(Boolean),
    });
  }

  async function refreshProtocolHandler() {
    try {
      protocolRegistered = await isProtocolHandlerRegistered();
    } catch {
      protocolRegistered = false;
    }
  }

  async function handleProtocolToggle(enabled: boolean) {
    protocolUpdating = true;
    try {
      await setProtocolHandler(enabled);
      await refreshProtocolHandler();

      if (protocolRegistered === enabled) {
        notifications.success(
          enabled ? 'RuaS Handles Roblox Links' : 'RuaS Stopped Handling Links',
          enabled
            ? 'Game links from your browser now open through RuaS.'
            : 'Roblox registers its own handler again the next time it updates.'
        );
      } else {
        notifications.warning(
          'Link Handler Unchanged',
          'Another app still owns roblox-player:// on this PC.'
        );
      }
    } catch (err) {
      notifications.error(
        'Could Not Update Link Handler',
        err instanceof Error ? err.message : String(err)
      );
      await refreshProtocolHandler();
    } finally {
      protocolUpdating = false;
    }
  }

  onMount(() => {
    isDesktop = '__TAURI_INTERNALS__' in window;
    if (isDesktop) void refreshProtocolHandler();
    if (!$robloxPath) void launcherStore.detectRoblox();
  });
</script>

<div class="space-y-8 animate-fade-in">
  <SettingsSection
    title="Roblox Configuration"
    icon="gamepad-2"
    description="Configure how RuaS finds and launches Roblox"
  >
    <div class="space-y-4">
      <div>
        <label class="font-medium text-base-content block mb-1" for="roblox-path">
          Roblox executable path
        </label>
        <p class="text-sm text-base-content/70 mb-2">Detected automatically when available.</p>
        <div class="flex flex-col sm:flex-row sm:items-center gap-2">
          <Input
            id="roblox-path"
            type="text"
            placeholder="Auto-detected"
            value={$robloxPath ?? ''}
            readonly
            class="flex-1 min-w-0"
          />
          <div class="flex items-center gap-2">
            <Button
              variant="secondary"
              size="sm"
              leftIcon="search"
              onclick={handleDetectRoblox}
              disabled={detectingRoblox}
              loading={detectingRoblox}
            >
              Detect
            </Button>
            {#if $robloxPath}
              <Button variant="ghost" size="sm" leftIcon="folder" onclick={handleOpenRobloxFolder}>
                Open
              </Button>
            {/if}
          </div>
        </div>
      </div>

      {#if $robloxPath}
        <Card padding="sm" class="bg-success/5 border-success/20">
          <div class="flex items-center gap-3">
            <Badge variant="success" dot>Detected</Badge>
            <span class="text-sm text-base-content/70 font-mono truncate">{$robloxPath}</span>
          </div>
        </Card>
      {:else}
        <Card padding="sm" class="bg-warning/5 border-warning/20">
          <div class="flex items-center gap-3">
            <Icon name="alert-triangle" class="w-5 h-5 text-warning flex-shrink-0" />
            <span class="text-sm text-base-content/70">
              Roblox not found. Use Detect, or install Roblox from
              <a href="https://www.roblox.com/download" target="_blank" rel="noreferrer" class="underline text-warning">
                roblox.com
              </a>.
            </span>
          </div>
        </Card>
      {/if}

      <SettingsToggle
        label="Auto-detect Roblox"
        description="Find the Roblox installation automatically on startup"
        checked={$launcherSettings.autoDetect}
        onChange={value => launcherSettings.update({ autoDetect: value })}
      />

      <SettingsToggle
        label="Kill existing Roblox processes"
        description="Close running Roblox instances before launching a new game"
        checked={$launcherSettings.killExisting}
        onChange={value => launcherSettings.update({ killExisting: value })}
      />

      <SettingsToggle
        label="Wait for game exit"
        description="Keep RuaS running until the launched game closes"
        checked={$launcherSettings.waitForExit}
        onChange={value => launcherSettings.update({ waitForExit: value })}
      />
    </div>
  </SettingsSection>

  {#if isDesktop}
    <SettingsSection
      title="Browser Links"
      icon="globe"
      description="Open Roblox game links from your browser through RuaS"
    >
      <div class="space-y-4">
        <SettingsToggle
          label="Handle roblox:// links"
          description="Registers RuaS for roblox:// and roblox-player:// links, so Play buttons on roblox.com launch through RuaS. Roblox reclaims the handler on its next update."
          checked={protocolRegistered}
          disabled={protocolUpdating}
          onChange={handleProtocolToggle}
        />

        {#if protocolRegistered}
          <Card padding="sm" class="bg-success/5 border-success/20">
            <div class="flex items-center gap-3">
              <Badge variant="success" dot>Active</Badge>
              <span class="text-sm text-base-content/70">
                roblox.com Play buttons now open through RuaS
              </span>
            </div>
          </Card>
        {/if}
      </div>
    </SettingsSection>
  {/if}

  <SettingsSection title="Launch Arguments" icon="terminal" description="Extra arguments passed to Roblox on launch">
    <div class="space-y-2">
      <label class="font-medium text-base-content block" for="launch-args">Custom arguments</label>
      <Input
        id="launch-args"
        type="text"
        placeholder="--arg1 --arg2=value"
        value={launchArgsText}
        onChange={handleLaunchArgsChange}
        class="font-mono text-sm"
      />
      <p class="text-xs text-base-content/60">Separate arguments with spaces. Common: --no-graphics, --d3d11.</p>
    </div>
  </SettingsSection>

  <SettingsSection title="Auto Updates" icon="refresh-cw" description="Configure automatic update behaviour">
    <div class="space-y-4">
      <SettingsToggle
        label="Enable auto-updates"
        description="Check for updates in the background"
        checked={$updaterSettings.enabled}
        onChange={value => updaterSettings.update({ enabled: value })}
      />

      <SettingsSelect
        label="Update channel"
        description="Choose which release channel to follow"
        options={[
          { value: 'stable', label: 'Stable - recommended' },
          { value: 'beta', label: 'Beta - early access' },
          { value: 'nightly', label: 'Nightly - bleeding edge' },
        ]}
        value={$updaterSettings.channel}
        onChange={value => updaterSettings.update({ channel: value as 'stable' | 'beta' | 'nightly' })}
      />

      <SettingsSelect
        label="Check interval"
        description="How often to check for updates"
        options={[
          { value: '1', label: 'Every hour' },
          { value: '4', label: 'Every 4 hours' },
          { value: '12', label: 'Every 12 hours' },
          { value: '24', label: 'Daily' },
          { value: '168', label: 'Weekly' },
        ]}
        value={String($updaterSettings.checkIntervalHours)}
        onChange={value => updaterSettings.update({ checkIntervalHours: Number(value) })}
      />

      <SettingsToggle
        label="Auto-download updates"
        description="Download updates automatically when available"
        checked={$updaterSettings.autoDownload}
        onChange={value => updaterSettings.update({ autoDownload: value })}
      />

      <SettingsToggle
        label="Auto-install updates"
        description="Install downloaded updates on next launch"
        checked={$updaterSettings.autoInstall}
        onChange={value => updaterSettings.update({ autoInstall: value })}
      />
    </div>
  </SettingsSection>

  <SettingsSection title="Startup" icon="play" description="Configure how RuaS behaves on launch">
    <div class="space-y-4">
      <SettingsToggle
        label="Start minimized"
        description="Start RuaS minimized"
        checked={$uiSettings.startMinimized}
        onChange={value => uiSettings.update({ startMinimized: value })}
      />

      <SettingsToggle
        label="Minimize to tray"
        description="Minimize to the system tray instead of the taskbar"
        checked={$uiSettings.minimizeToTray}
        onChange={value => uiSettings.update({ minimizeToTray: value })}
      />
    </div>
  </SettingsSection>
</div>
