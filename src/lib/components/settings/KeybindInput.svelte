<!-- Keybind Input Component -->
<script lang="ts">
  import type { KeybindProps } from '$lib/types';
  import Input from '$lib/components/ui/Input.svelte';
  import { onMount } from 'svelte';
  
  let { value = '', onChange, disabled = false, placeholder = 'Press keys...', allowedKeys } = $props();

  let listening = false;
  let displayValue = value;

  function formatKeyCombo(event: KeyboardEvent): string {
    const parts: string[] = [];
    if (event.ctrlKey || event.metaKey) parts.push(navigator.platform.includes('Mac') ? '⌘' : 'Ctrl');
    if (event.altKey) parts.push(navigator.platform.includes('Mac') ? '⌥' : 'Alt');
    if (event.shiftKey) parts.push('Shift');
    
    const key = event.key;
    if (key.length === 1) {
      parts.push(key.toUpperCase());
    } else if (!['Control', 'Alt', 'Shift', 'Meta'].includes(key)) {
      parts.push(key);
    }
    
    return parts.join(navigator.platform.includes('Mac') ? '' : ' + ');
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (!listening) return;
    
    event.preventDefault();
    
    if (['Escape', 'Backspace', 'Delete'].includes(event.key)) {
      onChange?.('');
      displayValue = '';
      listening = false;
      return;
    }
    
    const combo = formatKeyCombo(event);
    
    // Validate against allowed keys if provided
    if (allowedKeys && allowedKeys.length > 0) {
      const mainKey = event.key.toLowerCase();
      const hasModifier = event.ctrlKey || event.metaKey || event.altKey || event.shiftKey;
      if (!hasModifier && !allowedKeys.includes(mainKey)) {
        return;
      }
    }
    
    onChange?.(combo);
    displayValue = combo;
    listening = false;
  }

  function handleFocus() {
    listening = true;
    displayValue = 'Press keys...';
  }

  function handleBlur() {
    listening = false;
    displayValue = value || placeholder;
  }

  function handleClick(event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    listening = true;
    displayValue = 'Press keys...';
  }

  onMount(() => {
    displayValue = value || placeholder;
    document.addEventListener('keydown', handleKeyDown, true);
    document.addEventListener('click', () => {
      if (listening) {
        listening = false;
        displayValue = value || placeholder;
      }
    });
    
    return () => {
      document.removeEventListener('keydown', handleKeyDown, true);
    };
  });
</script>

<div class="space-y-1">
  <label class="font-medium text-base-content block">{label}</label>
  {#if description}
    <p class="text-sm text-base-content/70">{description}</p>
  {/if}
  <Input
    type="text"
    value={displayValue}
    placeholder={placeholder}
    {disabled}
    readonly
    leftIcon="keyboard"
    onfocus={handleFocus}
    onblur={handleBlur}
    onclick={handleClick}
    class="cursor-pointer bg-base-200 {listening ? 'border-primary' : ''}"
  />
  {#if listening}
    <p class="text-xs text-primary">Press key combination (Esc to clear)</p>
  {/if}
</div>