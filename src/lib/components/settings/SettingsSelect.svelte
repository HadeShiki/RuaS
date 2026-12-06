<!-- Settings Select Component -->
<script lang="ts">
  import type { SettingsSelectProps } from '$lib/types';
  import Select from '$lib/components/ui/Select.svelte';
  
  let { label, description, options, value, onChange, disabled = false, placeholder } = $props();
</script>

<div class="space-y-1">
  <label class="font-medium text-base-content block">{label}</label>
  {#if description}
    <p class="text-sm text-base-content/70">{description}</p>
  {/if}
  <Select {options} {value} {onChange} {disabled} {placeholder} />
</div>