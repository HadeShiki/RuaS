<!-- Advanced Settings Page -->
<script lang="ts">
  import { advancedSettings, settingsStore } from '$lib/stores/settings';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import SettingsToggle from '$lib/components/settings/SettingsToggle.svelte';
  import SettingsSelect from '$lib/components/settings/SettingsSelect.svelte';
  import KeybindInput from '$lib/components/settings/KeybindInput.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { notifications } from '$lib/stores/notifications';

  let customCssText = $state('');
  let shortcuts = $state({ quickLaunch: 'Ctrl+Shift+L', toggleWindow: 'Ctrl+Shift+R', openSettings: 'Ctrl+,' });

  $effect(() => {
    customCssText = $advancedSettings.customCss ?? '';
  });

  function handleReset() {
    if (!confirm('Reset all settings to defaults?')) return;
    settingsStore.reset();
    notifications.warning('Settings Reset', 'All settings have been restored to defaults');
  }

  function handleClearData() {
    if (!confirm('Delete all RuaS data? This cannot be undone.')) return;
    settingsStore.reset();
    try {
      localStorage.clear();
    } catch {
      // Storage may be unavailable.
    }
    notifications.error('Data Cleared', 'All local data has been removed');
  }
</script>

<div class="space-y-8 animate-fade-in">
  <SettingsSection title="Logging" icon="file-text" description="Configure logging verbosity and output">
    <div class="space-y-4">
      <SettingsSelect
        label="Log level"
        description="Minimum level written to the log file"
        options={[
          { value: 'trace', label: 'Trace - most verbose' },
          { value: 'debug', label: 'Debug - detailed debugging info' },
          { value: 'info', label: 'Info - general information' },
          { value: 'warn', label: 'Warn - warnings only' },
          { value: 'error', label: 'Error - errors only' },
        ]}
        value={$advancedSettings.logLevel}
        onChange={value =>
          advancedSettings.update({ logLevel: value as 'trace' | 'debug' | 'info' | 'warn' | 'error' })}
      />

      <SettingsToggle
        label="Debug mode"
        description="Enable additional debug information"
        checked={$advancedSettings.debugMode}
        onChange={value => advancedSettings.update({ debugMode: value })}
      />
    </div>
  </SettingsSection>

  <SettingsSection title="Privacy & Telemetry" icon="shield" description="Configure data collection">
    <div class="space-y-4">
      <SettingsToggle
        label="Enable telemetry"
        description="Send anonymous usage statistics"
        checked={$advancedSettings.telemetryEnabled}
        onChange={value => advancedSettings.update({ telemetryEnabled: value })}
      />

      <SettingsToggle
        label="Hardware acceleration"
        description="Use GPU acceleration (requires restart)"
        checked={$advancedSettings.hardwareAcceleration}
        onChange={value => advancedSettings.update({ hardwareAcceleration: value })}
      />
    </div>
  </SettingsSection>

  <SettingsSection
    title="Experimental Features"
    icon="flask-conical"
    description="Enable features that may be unstable"
  >
    <div class="space-y-4">
      <SettingsToggle
        label="Experimental features"
        description="Enable features still in development"
        checked={$advancedSettings.experimentalFeatures}
        onChange={value => advancedSettings.update({ experimentalFeatures: value })}
      />

      <Card padding="sm" class="bg-warning/5 border-warning/20">
        <div class="flex items-start gap-3">
          <Icon name="alert-triangle" class="w-5 h-5 text-warning flex-shrink-0 mt-0.5" />
          <div>
            <p class="font-medium text-base-content">Warning</p>
            <p class="text-sm text-base-content/70 mt-1">
              Experimental features can cause instability or unexpected behaviour.
            </p>
          </div>
        </div>
      </Card>
    </div>
  </SettingsSection>

  <SettingsSection title="Custom CSS" icon="code" description="Inject custom CSS to restyle the interface">
    <div class="space-y-2">
      <label class="font-medium text-base-content block" for="custom-css">Custom CSS</label>
      <textarea
        id="custom-css"
        class="textarea textarea-bordered w-full font-mono text-sm h-48"
        placeholder="/* Your custom CSS here */"
        bind:value={customCssText}
        oninput={() => advancedSettings.update({ customCss: customCssText })}
      ></textarea>
      <p class="text-xs text-base-content/60">Changes apply immediately and are stored locally.</p>
    </div>
  </SettingsSection>

  <SettingsSection title="Keyboard Shortcuts" icon="keyboard" description="Global shortcuts used by RuaS">
    <div class="space-y-4">
      <KeybindInput
        label="Quick launch"
        description="Open the quick launch dialog from anywhere"
        value={shortcuts.quickLaunch}
        onChange={value => (shortcuts = { ...shortcuts, quickLaunch: value })}
      />
      <KeybindInput
        label="Toggle window"
        description="Show or hide the RuaS window"
        value={shortcuts.toggleWindow}
        onChange={value => (shortcuts = { ...shortcuts, toggleWindow: value })}
      />
      <KeybindInput
        label="Open settings"
        description="Open settings directly"
        value={shortcuts.openSettings}
        onChange={value => (shortcuts = { ...shortcuts, openSettings: value })}
      />
    </div>
  </SettingsSection>

  <SettingsSection title="Danger Zone" icon="alert-triangle" description="Irreversible actions">
    <Card padding="sm" class="bg-error/5 border-error/20">
      <div class="flex flex-col sm:flex-row sm:items-center gap-3">
        <div class="flex-1">
          <p class="font-medium text-base-content">Reset all settings</p>
          <p class="text-sm text-base-content/70 mt-1">Restore every setting to its default value.</p>
        </div>
        <Button variant="danger" size="sm" onclick={handleReset}>Reset Settings</Button>
      </div>
    </Card>

    <Card padding="sm" class="bg-error/5 border-error/20">
      <div class="flex flex-col sm:flex-row sm:items-center gap-3">
        <div class="flex-1">
          <p class="font-medium text-base-content">Clear all data</p>
          <p class="text-sm text-base-content/70 mt-1">Delete local settings and cached data.</p>
        </div>
        <Button variant="danger" size="sm" onclick={handleClearData}>Clear Data</Button>
      </div>
    </Card>
  </SettingsSection>
</div>
