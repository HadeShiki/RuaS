<!-- General Settings Page -->
<script lang="ts">
  import { launcherSettings, updaterSettings } from '$lib/stores/settings';
  import { launcherStore, robloxPath, detecting } from '$lib/stores/launcher';
  import { notifications } from '$lib/stores/notifications';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import SettingsToggle from '$lib/components/settings/SettingsToggle.svelte';
  import SettingsSelect from '$lib/components/settings/SettingsSelect.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import { onMount } from 'svelte';
  
  let robloxPathInput = '';
  let detectingRoblox = false;

  async function handleDetectRoblox() {
    detectingRoblox = true;
    try {
      await launcherStore.detectRoblox();
      notifications.success('Detection Complete', 'Roblox path has been detected');
    } catch {
      notifications.error('Detection Failed', 'Could not find Roblox installation');
    } finally {
      detectingRoblox = false;
    }
  }

  async function handleOpenRobloxFolder() {
    const path = $robloxPath;
    if (path) {
      await import('@tauri-apps/plugin-opener').then(m => m.revealItemInDir(path));
    }
  }

  onMount(() => {
    robloxPath.subscribe(p => { robloxPathInput = p ?? ''; })();
  });
</script>

<div class="space-y-8 animate-fade-in">
  <!-- Roblox Configuration -->
  <SettingsSection title="Roblox Configuration" icon="gamepad-2" description="Configure how RuaS finds and launches Roblox">
    <div class="space-y-4">
      <div class="flex items-center gap-4">
        <div class="flex-1">
          <label class="font-medium text-base-content block mb-1">Roblox Executable Path</label>
          <p class="text-sm text-base-content/70">Leave empty for auto-detection</p>
        </div>
        <div class="flex items-center gap-2">
          <Input
            type="text"
            placeholder="Auto-detected"
            value={robloxPathInput}
            readonly
            class="flex-1 bg-base-200"
          />
          <Button variant="secondary" size="sm" leftIcon="search" onclick={handleDetectRoblox} disabled={detectingRoblox} loading={detectingRoblox}>
            Detect
          </Button>
          {#if $robloxPath}
            <Button variant="ghost" size="sm" leftIcon="folder" onclick={handleOpenRobloxFolder}>
              Open
            </Button>
          {/if}
        </div>
      </div>

      {#if $robloxPath}
        <Card padding="md" class="bg-success/5 border-success/20">
          <div class="flex items-center justify-between">
            <div class="flex items-center gap-3">
              <Badge variant="success" dot>Roblox Detected</Badge>
              <span class="text-sm text-base-content/70 font-mono truncate flex-1">{$robloxPath}</span>
            </div>
          </div>
        </Card>
      {:else}
        <Card padding="md" class="bg-warning/5 border-warning/20">
          <div class="flex items-center gap-3">
            <Icon name="alert-triangle" class="w-5 h-5 text-warning flex-shrink-0" />
            <span class="text-sm text-base-content/70">Roblox not found. Click "Detect" or install Roblox from <a href="https://roblox.com" target="_blank" class="underline text-warning hover:text-warning/80">roblox.com</a></span>
          </div>
        </Card>
      {/if}

      <SettingsToggle
        label="Auto-detect Roblox"
        description="Automatically find Roblox installation on startup"
        checked={$launcherSettings.autoDetect}
        onChange={v => launcherSettings.update({ autoDetect: v })}
      />

      <SettingsToggle
        label="Kill existing Roblox processes"
        description="Close any running Roblox instances before launching a new game"
        checked={$launcherSettings.killExisting}
        onChange={v => launcherSettings.update({ killExisting: v })}
      />

      <SettingsToggle
        label="Wait for game exit"
        description="Keep RuaS running until the launched game closes"
        checked={$launcherSettings.waitForExit}
        onChange={v => launcherSettings.update({ waitForExit: v })}
      />
    </div>
  </SettingsSection>

  <!-- Launch Arguments -->
  <SettingsSection title="Launch Arguments" icon="terminal" description="Custom arguments passed to Roblox on launch">
    <div class="space-y-4">
      <div>
        <label class="font-medium text-base-content block mb-1">Custom Launch Arguments</label>
        <p class="text-sm text-base-content/70">One argument per line. These will be appended to every launch.</p>
      </div>
      <Input
        type="text"
        placeholder="--arg1 --arg2=value"
        class="font-mono text-sm"
      />
      <p class="text-xs text-base-content/50">Common arguments: --no-graphics, --disable-beta, --d3d11, --d3d12</p>
    </div>
  </SettingsSection>

  <!-- Update Settings -->
  <SettingsSection title="Auto Updates" icon="refresh-cw" description="Configure automatic update behavior">
    <div class="space-y-4">
      <SettingsToggle
        label="Enable auto-updates"
        description="Automatically check for updates in the background"
        checked={$updaterSettings.enabled}
        onChange={v => updaterSettings.update({ enabled: v })}
      />

      <SettingsSelect
        label="Update Channel"
        description="Choose which release channel to follow"
        options={[
          { value: 'stable', label: 'Stable - Recommended for most users' },
          { value: 'beta', label: 'Beta - Early access to new features' },
          { value: 'nightly', label: 'Nightly - Bleeding edge, may be unstable' },
        ]}
        value={$updaterSettings.channel}
        onChange={v => updaterSettings.update({ channel: v })}
      />

      <SettingsSelect
        label="Check Interval"
        description="How often to check for updates"
        options={[
          { value: '1', label: 'Every hour' },
          { value: '4', label: 'Every 4 hours' },
          { value: '12', label: 'Every 12 hours' },
          { value: '24', label: 'Daily' },
          { value: '168', label: 'Weekly' },
        ]}
        value={String($updaterSettings.checkIntervalHours)}
        onChange={v => updaterSettings.update({ checkIntervalHours: parseInt(v) })}
      />

      <SettingsToggle
        label="Auto-download updates"
        description="Automatically download updates when available"
        checked={$updaterSettings.autoDownload}
        onChange={v => updaterSettings.update({ autoDownload: v })}
      />

      <SettingsToggle
        label="Auto-install updates"
        description="Automatically install downloaded updates on next launch"
        checked={$updaterSettings.autoInstall}
        onChange={v => updaterSettings.update({ autoInstall: v })}
      />
    </div>
  </SettingsSection>

  <!-- Startup Behavior -->
  <SettingsSection title="Startup" icon="play" description="Configure how RuaS behaves on launch">
    <div class="space-y-4">
      <SettingsToggle
        label="Start minimized"
        description="Start RuaS minimized to system tray"
        checked={$updaterSettings.startMinimized ?? false}
        onChange={v => updaterSettings.update({ startMinimized: v })}
      />

      <SettingsToggle
        label="Minimize to tray"
        description="Minimize to system tray instead of taskbar"
        checked={$updaterSettings.minimizeToTray ?? true}
        onChange={v => updaterSettings.update({ minimizeToTray: v })}
      />
    </div>
  </SettingsSection>
</div>