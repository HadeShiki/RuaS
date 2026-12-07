<!-- Settings Select Component -->
<script lang="ts">
  import type { SelectOption } from '$lib/types';
  import Select from '$lib/components/ui/Select.svelte';

  let {
    label,
    description,
    options,
    value = '',
    onChange,
    disabled = false,
    placeholder,
  }: {
    label: string;
    description?: string;
    options: SelectOption[];
    value?: string;
    onChange: (value: string) => void;
    disabled?: boolean;
    placeholder?: string;
  } = $props();

  const uid = $props.id();
  const labelId = `${uid}-label`;
  const descriptionId = `${uid}-description`;
</script>

<div class="space-y-1">
  <p id={labelId} class="font-medium text-base-content block">{label}</p>
  {#if description}
    <p id={descriptionId} class="text-sm text-base-content/70">{description}</p>
  {/if}
  <Select
    {options}
    {value}
    {onChange}
    {disabled}
    {placeholder}
    labelledby={labelId}
    describedby={description ? descriptionId : undefined}
  />
</div>
