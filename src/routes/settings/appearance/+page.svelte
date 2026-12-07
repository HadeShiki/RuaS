<!-- Appearance Settings Page -->
<script lang="ts">
  import { uiSettings } from '$lib/stores/settings';
  import { themeStore } from '$lib/stores/theme';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import SettingsToggle from '$lib/components/settings/SettingsToggle.svelte';
  import SettingsSelect from '$lib/components/settings/SettingsSelect.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { ACCENT_COLORS, THEMES } from '$lib/utils';
  import type { Theme } from '$lib/types';

  function setTheme(theme: string) {
    themeStore.set(theme as Theme);
    uiSettings.update({ theme: theme as Theme });
  }
</script>

<div class="space-y-8 animate-fade-in">
  <SettingsSection title="Theme" icon="palette" description="Choose your preferred colour scheme">
    <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
      {#each THEMES as theme (theme.id)}
        <Button
          variant={$themeStore === theme.id ? 'primary' : 'outline'}
          class="flex-col items-start gap-2 p-4 h-auto min-h-[6.25rem]"
          onclick={() => setTheme(theme.id)}
        >
          <span class="flex items-center gap-2">
            <Icon name={theme.icon} class="w-5 h-5" />
            <span class="font-medium">{theme.label}</span>
          </span>
          <span class="text-sm font-normal opacity-80 text-left">{theme.description}</span>
        </Button>
      {/each}
    </div>
  </SettingsSection>

  <SettingsSection
    title="Accent colour"
    icon="droplet"
    description="Customise the primary accent colour used throughout the app"
  >
    <div class="space-y-4">
      <div class="flex flex-wrap gap-2">
        {#each ACCENT_COLORS as color (color.value)}
          <Button
            variant={$uiSettings.accentColor === color.value ? 'primary' : 'ghost'}
            class="gap-2"
            onclick={() => uiSettings.update({ accentColor: color.value })}
          >
            <span
              class="w-4 h-4 rounded-full border border-base-300 flex-shrink-0"
              style="background-color: {color.value};"
              aria-hidden="true"
            ></span>
            <span class="font-medium">{color.name}</span>
            {#if $uiSettings.accentColor === color.value}
              <Icon name="check" class="w-4 h-4" />
            {/if}
          </Button>
        {/each}
      </div>

      <div class="flex items-center gap-3">
        <label class="font-medium text-base-content min-w-[7.5rem]" for="accent-custom">Custom colour</label>
        <Input
          id="accent-custom"
          type="color"
          value={$uiSettings.accentColor}
          onChange={value => uiSettings.update({ accentColor: value })}
          class="w-14"
        />
        <label class="sr-only" for="accent-hex">Accent colour hex value</label>
        <Input
          id="accent-hex"
          type="text"
          value={$uiSettings.accentColor}
          onChange={value => uiSettings.update({ accentColor: value })}
          placeholder="#38bdf8"
          class="font-mono text-sm w-36"
        />
      </div>
    </div>
  </SettingsSection>

  <SettingsSection title="Interface" icon="sliders" description="Configure UI animations and layout">
    <div class="space-y-4">
      <SettingsToggle
        label="Enable animations"
        description="Smooth transitions and animations throughout the app"
        checked={$uiSettings.animationsEnabled}
        onChange={value => uiSettings.update({ animationsEnabled: value })}
      />

      <SettingsToggle
        label="Reduced motion"
        description="Reduce motion for accessibility"
        checked={$uiSettings.reducedMotion}
        onChange={value => uiSettings.update({ reducedMotion: value })}
      />

      <SettingsToggle
        label="Compact mode"
        description="Reduce spacing for a denser interface"
        checked={$uiSettings.compactMode}
        onChange={value => uiSettings.update({ compactMode: value })}
      />
    </div>
  </SettingsSection>

  <SettingsSection title="Language" icon="globe" description="Select your preferred language">
    <SettingsSelect
      label="Interface language"
      description="Choose the language for the RuaS interface"
      options={[
        { value: 'en', label: 'English' },
        { value: 'es', label: 'Español' },
        { value: 'fr', label: 'Français' },
        { value: 'de', label: 'Deutsch' },
        { value: 'ja', label: '日本語' },
        { value: 'ko', label: '한국어' },
        { value: 'zh-CN', label: '中文 (简体)' },
        { value: 'zh-TW', label: '中文 (繁體)' },
        { value: 'pt-BR', label: 'Português (Brasil)' },
        { value: 'ru', label: 'Русский' },
        { value: 'tr', label: 'Türkçe' },
        { value: 'pl', label: 'Polski' },
        { value: 'it', label: 'Italiano' },
      ]}
      value={$uiSettings.language}
      onChange={value => uiSettings.update({ language: value })}
    />
  </SettingsSection>
</div>
