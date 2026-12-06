<!-- Toggle Component -->
<script lang="ts">
  import type { ToggleProps } from '$lib/types';
  
  let {
    checked = false,
    onChange,
    disabled = false,
    label,
    description,
    size = 'md',
    class: className,
    id,
    'data-testid': testId,
  } = $props();

  const sizeClasses = {
    sm: 'w-8 h-5',
    md: 'w-11 h-6',
    lg: 'w-14 h-7',
  };

  const thumbSizeClasses = {
    sm: 'w-4 h-4',
    md: 'w-5 h-5',
    lg: 'w-6 h-6',
  };

  function handleClick() {
    if (disabled) return;
    onChange?.(!checked);
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === ' ' || event.key === 'Enter') {
      event.preventDefault();
      handleClick();
    }
  }
</script>

<label
  class="flex items-start gap-3 cursor-pointer {disabled ? 'opacity-50 cursor-not-allowed' : ''} {className ?? ''}"
  {id}
  data-testid={testId}
>
  <button
    type="button"
    role="switch"
    aria-checked={checked}
    aria-disabled={disabled}
    aria-label={label ?? 'Toggle'}
    class="relative inline-flex shrink-0 {sizeClasses[size]} rounded-full border-2 transition-all duration-180 ease-out focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-base-100 {checked ? 'bg-primary border-primary' : 'bg-base-300 border-base-300'}"
    {disabled}
    onclick={handleClick}
    onkeydown={handleKeydown}
  >
    <span
      class="absolute top-1/2 left-1 bg-white rounded-full shadow-sm transition-transform duration-180 ease-out {checked ? 'translate-x-full -translate-y-1/2' : '-translate-x-1/2 -translate-y-1/2'} {thumbSizeClasses[size]}"
      aria-hidden="true"
    ></span>
  </button>

  {#if label || description}
    <div class="flex flex-col min-w-0">
      {#if label}
        <span class="font-medium text-base-content">{label}</span>
      {/if}
      {#if description}
        <span class="text-sm text-base-content/60">{description}</span>
      {/if}
    </div>
  {/if}
</label>