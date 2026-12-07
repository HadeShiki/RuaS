<!-- Settings Toggle Component -->
<script lang="ts">
  let {
    label,
    description,
    checked = false,
    onChange,
    disabled = false,
  }: {
    label: string;
    description?: string;
    checked?: boolean;
    onChange: (checked: boolean) => void;
    disabled?: boolean;
  } = $props();

  const uid = $props.id();
  const labelId = `${uid}-label`;
  const descriptionId = `${uid}-description`;
</script>

<div class="flex items-center justify-between gap-4">
  <div class="flex-1 min-w-0">
    <p id={labelId} class="font-medium text-base-content">{label}</p>
    {#if description}
      <p id={descriptionId} class="text-sm text-base-content/70 mt-0.5">{description}</p>
    {/if}
  </div>

  <button
    type="button"
    role="switch"
    aria-checked={checked}
    aria-disabled={disabled}
    aria-labelledby={labelId}
    aria-describedby={description ? descriptionId : undefined}
    class="toggle-track relative inline-flex shrink-0 w-11 h-6 rounded-full border-2 mt-0.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-base-100 {checked ? 'bg-primary border-primary' : 'bg-base-300 border-base-300'} {disabled ? 'opacity-50 cursor-not-allowed' : 'cursor-pointer'}"
    {disabled}
    onclick={() => !disabled && onChange(!checked)}
  >
    <span class="toggle-thumb" aria-hidden="true"></span>
  </button>
</div>
