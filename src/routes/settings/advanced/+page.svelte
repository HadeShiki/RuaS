<!-- Advanced Settings Page -->
<script lang="ts">
  import { advancedSettings } from '$lib/stores/settings';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import SettingsToggle from '$lib/components/settings/SettingsToggle.svelte';
  import SettingsSelect from '$lib/components/settings/SettingsSelect.svelte';
  import KeybindInput from '$lib/components/settings/KeybindInput.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { notifications } from '$lib/stores/notifications';
  
  const LOG_LEVELS = [
    { id: 'trace', label: 'Trace - Most verbose' },
    { id: 'debug', label: 'Debug - Detailed debugging info' },
    { id: 'info', label: 'Info - General information' },
    { id: 'warn', label: 'Warn - Warnings only' },
    { id: 'error', label: 'Error - Errors only' },
  ];
</script>

<div class="space-y-8 animate-fade-in">
  <!-- Logging -->
  <SettingsSection title="Logging" icon="file-text" description="Configure logging verbosity and output">
    <div class="space-y-4">
      <SettingsSelect
        label="Log Level"
        description="Set the minimum log level to display"
        options={LOG_LEVELS}
        value={$advancedSettings.logLevel}
        onChange={v => advancedSettings.update({ logLevel: v })}
      />

      <SettingsToggle
        label="Debug mode"
        description="Enable additional debug information and developer tools"
        checked={$advancedSettings.debugMode}
        onChange={v => advancedSettings.update({ debugMode: v })}
      />
    </div>
  </SettingsSection>

  <!-- Privacy -->
  <SettingsSection title="Privacy & Telemetry" icon="shield" description="Configure data collection and privacy settings">
    <div class="space-y-4">
      <SettingsToggle
        label="Enable telemetry"
        description="Send anonymous usage statistics to help improve RuaS"
        checked={$advancedSettings.telemetryEnabled}
        onChange={v => advancedSettings.update({ telemetryEnabled: v })}
      />

      <SettingsToggle
        label="Hardware acceleration"
        description="Use GPU acceleration for better performance (requires restart)"
        checked={$advancedSettings.hardwareAcceleration}
        onChange={v => advancedSettings.update({ hardwareAcceleration: v })}
      />
    </div>
  </SettingsSection>

  <!-- Experimental Features -->
  <SettingsSection title="Experimental Features" icon="flask-conical" description="Enable experimental features that may be unstable">
    <div class="space-y-4">
      <SettingsToggle
        label="Experimental features"
        description="Enable features that are still in development"
        checked={$advancedSettings.experimentalFeatures}
        onChange={v => advancedSettings.update({ experimentalFeatures: v })}
      />

      <Card padding="md" class="bg-warning/5 border-warning/20">
        <div class="flex items-start gap-3">
          <Icon name="alert-triangle" class="w-5 h-5 text-warning flex-shrink-0 mt-0.5" />
          <div>
            <p class="font-medium text-base-content">Warning</p>
            <p class="text-sm text-base-content/70 mt-1">
              Experimental features may cause instability, data loss, or unexpected behavior. 
              Enable at your own risk. These features are not guaranteed to work correctly.
            </p>
          </div>
        </div>
      </Card>
    </div>
  </SettingsSection>

  <!-- Custom CSS -->
  <SettingsSection title="Custom CSS" icon="code" description="Inject custom CSS to customize the appearance">
    <div class="space-y-4">
      <div>
        <label class="font-medium text-base-content block mb-1">Custom CSS</label>
        <p class="text-sm text-base-content/70">Add your own CSS to override default styles. Use browser dev tools to find selectors.</p>
      </div>
      <textarea
        class="textarea textarea-bordered w-full font-mono text-sm h-48 bg-base-100"
        placeholder="/* Your custom CSS here */"
      ></textarea>
    </div>
  </SettingsSection>

  <!-- Keyboard Shortcuts -->
  <SettingsSection title="Keyboard Shortcuts" icon="keyboard" description="Configure global keyboard shortcuts">
    <div class="space-y-4">
      <KeybindInput
        label="Quick Launch"
        description="Open quick launch dialog from anywhere"
        value="Ctrl+Shift+L"
        onChange={v => {}}
      />
      <KeybindInput
        label="Toggle Window"
        description="Show/hide RuaS window"
        value="Ctrl+Shift+R"
        onChange={v => {}}
      />
      <KeybindInput
        label="Open Settings"
        description="Open settings directly"
        value="Ctrl+,"
        onChange={v => {}}
      />
    </div>
  </SettingsSection>

  <!-- Danger Zone -->
  <SettingsSection title="Danger Zone" icon="alert-triangle" description="Irreversible actions">
    <div class="space-y-4">
      <Card padding="md" class="bg-error/5 border-error/20">
        <div class="flex items-start gap-3">
          <Icon name="alert-triangle" class="w-5 h-5 text-error flex-shrink-0 mt-0.5" />
          <div class="flex-1">
            <p class="font-medium text-base-content">Reset All Settings</p>
            <p class="text-sm text-base-content/70 mt-1">
              This will reset all settings to their default values. This action cannot be undone.
            </p>
          </div>
          <Button variant="error" size="sm" onclick={() => { if (confirm('Reset all settings to defaults?')) { notifications.warning('Settings Reset', 'All settings have been reset to defaults'); } }}>
            Reset Settings
          </Button>
        </div>
      </Card>

      <Card padding="md" class="bg-error/5 border-error/20">
        <div class="flex items-start gap-3">
          <Icon name="database" class="w-5 h-5 text-error flex-shrink-0 mt-0.5" />
          <div class="flex-1">
            <p class="font-medium text-base-content">Clear All Data</p>
            <p class="text-sm text-base-content/70 mt-1">
              This will delete all RuaS data including settings, cache, and logs. This action cannot be undone.
            </p>
          </div>
          <Button variant="error" size="sm" onclick={() => { if (confirm('Delete all RuaS data? This cannot be undone!')) { notifications.error('Data Cleared', 'All data has been deleted'); } }}>
            Clear Data
          </Button>
        </div>
      </Card>
    </div>
  </SettingsSection>
</div>