<!-- Keybind Input Component -->
<script lang="ts">
  import Icon from '$lib/components/ui/Icon.svelte';

  let {
    label,
    description,
    value = '',
    onChange,
    disabled = false,
    placeholder = 'Press keys...',
  }: {
    label: string;
    description?: string;
    value?: string;
    onChange: (value: string) => void;
    disabled?: boolean;
    placeholder?: string;
  } = $props();

  let listening = $state(false);

  function formatCombo(event: KeyboardEvent): string {
    const parts: string[] = [];
    const isMac = navigator.platform.includes('Mac');

    if (event.ctrlKey || event.metaKey) parts.push(isMac ? 'Cmd' : 'Ctrl');
    if (event.altKey) parts.push(isMac ? 'Option' : 'Alt');
    if (event.shiftKey) parts.push('Shift');

    if (event.key.length === 1) {
      parts.push(event.key.toUpperCase());
    } else if (!['Control', 'Alt', 'Shift', 'Meta'].includes(event.key)) {
      parts.push(event.key);
    }

    return parts.join('+');
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (!listening) return;

    event.preventDefault();

    if (['Escape', 'Backspace', 'Delete'].includes(event.key)) {
      onChange('');
      listening = false;
      return;
    }

    if (['Control', 'Alt', 'Shift', 'Meta'].includes(event.key)) return;

    onChange(formatCombo(event));
    listening = false;
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

<div class="space-y-1">
  <p class="font-medium text-base-content block">{label}</p>
  {#if description}
    <p class="text-sm text-base-content/70">{description}</p>
  {/if}

  <button
    type="button"
    class="input input-bordered w-full flex items-center justify-between gap-2 text-left {listening ? 'border-primary' : ''}"
    {disabled}
    onclick={() => (listening = true)}
    aria-label={`${label}: ${value || placeholder}`}
  >
    <span class="flex items-center gap-2 {value ? 'font-mono text-base-content' : 'text-base-content/50'}">
      <Icon name="keyboard" class="w-4 h-4 text-base-content/50" />
      {listening ? 'Press keys...' : value || placeholder}
    </span>
    {#if value && !listening}
      <Icon name="edit" class="w-4 h-4 text-base-content/40" />
    {/if}
  </button>

  {#if listening}
    <p class="text-xs text-primary">Press a key combination (Esc to clear)</p>
  {/if}
</div>
