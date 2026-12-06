<!-- Settings Toggle Component -->
<script lang="ts">
  import type { SettingsToggleProps } from '$lib/types';
  import Toggle from '$lib/components/ui/Toggle.svelte';
  
  let { label, description, checked, onChange, disabled = false } = $props();
</script>

<div class="flex items-center justify-between">
  <div class="flex-1">
    <label class="font-medium text-base-content">{label}</label>
    {#if description}
      <p class="text-sm text-base-content/70 mt-0.5">{description}</p>
    {/if}
  </div>
  <Toggle {checked} {onChange} {disabled} />
</div>