<!-- Appearance Settings Page -->
<script lang="ts">
  import { uiSettings } from '$lib/stores/settings';
  import { themeStore } from '$lib/stores/theme';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import SettingsToggle from '$lib/components/settings/SettingsToggle.svelte';
  import SettingsSelect from '$lib/components/settings/SettingsSelect.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import { onMount } from 'svelte';
  
  const ACCENT_COLORS = [
    { name: 'Blue', value: '#2a7fff' },
    { name: 'Purple', value: '#a855f7' },
    { name: 'Green', value: '#10b981' },
    { name: 'Orange', value: '#f59e0b' },
    { name: 'Red', value: '#ef4444' },
    { name: 'Cyan', value: '#06b6d4' },
    { name: 'Pink', value: '#ec4899' },
  ];

  const THEMES = [
    { id: 'system', label: 'System', icon: 'monitor', description: 'Match system preference' },
    { id: 'light', label: 'Light', icon: 'sun', description: 'Always use light theme' },
    { id: 'dark', label: 'Dark', icon: 'moon', description: 'Always use dark theme' },
  ];
</script>

<div class="space-y-8 animate-fade-in">
  <!-- Theme -->
  <SettingsSection title="Theme" icon="palette" description="Choose your preferred color scheme">
    <div class="space-y-4">
      <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
        {#each THEMES as theme}
          <Button
            variant={$themeStore === theme.id ? 'primary' : 'outline'}
            class="flex flex-col items-start gap-2 p-4 text-left h-auto min-h-[100px]"
            onclick={() => $themeStore.set(theme.id)}
          >
            <div class="flex items-center gap-2">
              <Icon name={theme.icon} class="w-5 h-5" />
              <span class="font-medium">{theme.label}</span>
            </div>
            <p class="text-sm text-base-content/70">{theme.description}</p>
          </Button>
        {/each}
      </div>
    </div>
  </SettingsSection>

  <!-- Accent Color -->
  <SettingsSection title="Accent Color" icon="droplet" description="Customize the primary accent color used throughout the app">
    <div class="space-y-4">
      <div class="flex flex-wrap gap-3">
        {#each ACCENT_COLORS as color}
          <Button
            variant={$uiSettings.accentColor === color.value ? 'primary' : 'ghost'}
            class="flex items-center gap-2 px-4 py-2"
            style="--btn-bg: {color.value}; --btn-text: white;"
            onclick={() => uiSettings.update({ accentColor: color.value })}
          >
            <span 
              class="w-5 h-5 rounded-full border-2 border-base-300 flex-shrink-0" 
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
        <label class="font-medium text-base-content min-w-[120px]">Custom Color</label>
        <Input
          type="color"
          value={$uiSettings.accentColor}
          onChange={v => uiSettings.update({ accentColor: v })}
          class="w-12 h-10 p-0 rounded-lg cursor-pointer"
        />
        <Input
          type="text"
          value={$uiSettings.accentColor}
          onChange={v => uiSettings.update({ accentColor: v })}
          placeholder="#2a7fff"
          class="font-mono text-sm w-32"
        />
      </div>
    </div>
  </SettingsSection>

  <!-- UI Behavior -->
  <SettingsSection title="Interface" icon="sliders" description="Configure UI animations and layout">
    <div class="space-y-4">
      <SettingsToggle
        label="Enable animations"
        description="Enable smooth transitions and animations throughout the app"
        checked={$uiSettings.animationsEnabled}
        onChange={v => uiSettings.update({ animationsEnabled: v })}
      />

      <SettingsToggle
        label="Reduced motion"
        description="Reduce motion for accessibility (respects system preference)"
        checked={$uiSettings.reducedMotion}
        onChange={v => uiSettings.update({ reducedMotion: v })}
      />

      <SettingsToggle
        label="Compact mode"
        description="Reduce spacing and padding for a denser interface"
        checked={$uiSettings.compactMode}
        onChange={v => uiSettings.update({ compactMode: v })}
      />
    </div>
  </SettingsSection>

  <!-- Language -->
  <SettingsSection title="Language" icon="globe" description="Select your preferred language">
    <div class="space-y-4">
      <SettingsSelect
        label="Interface Language"
        description="Choose the language for RuaS interface"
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
        onChange={v => uiSettings.update({ language: v })}
      />
    </div>
  </SettingsSection>
</div>