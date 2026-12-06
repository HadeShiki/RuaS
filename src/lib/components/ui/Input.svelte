<!-- Input Component -->
<script lang="ts">
  import type { InputProps } from '$lib/types';
  import { createEventDispatcher } from 'svelte';
  
  let {
    type = 'text',
    placeholder,
    value = '',
    disabled = false,
    required = false,
    error = false,
    success = false,
    leftIcon,
    rightIcon,
    onChange,
    onBlur,
    onFocus,
    onKeyDown,
    class: className,
    id,
    'data-testid': testId,
    ...restProps
  } = $props();

  const dispatch = createEventDispatcher<{
    change: string;
    blur: void;
    focus: void;
    keydown: KeyboardEvent;
  }>();

  function handleChange(event: Event) {
    const target = event.target as HTMLInputElement;
    const newValue = target.value;
    onChange?.(newValue);
    dispatch('change', newValue);
  }

  function handleBlur(event: FocusEvent) {
    onBlur?.();
    dispatch('blur');
  }

  function handleFocus(event: FocusEvent) {
    onFocus?.();
    dispatch('focus');
  }

  function handleKeyDown(event: KeyboardEvent) {
    onKeyDown?.(event);
    dispatch('keydown', event);
  }
</script>

<div class="relative">
  {#if leftIcon}
    <div class="absolute inset-y-0 left-0 flex items-center pl-3 pointer-events-none text-base-content/50">
      <span data-svelte-icon={leftIcon}></span>
    </div>
  {/if}

  <input
    type={type}
    placeholder={placeholder}
    value={value}
    {disabled}
    {required}
    class="input input-bordered w-full {error ? 'input-error' : ''} {success ? 'input-success' : ''} {leftIcon ? 'pl-10' : ''} {rightIcon ? 'pr-10' : ''} {className ?? ''}"
    {id}
    data-testid={testId}
    oninput={handleChange}
    onblur={handleBlur}
    onfocus={handleFocus}
    onkeydown={handleKeyDown}
    {...restProps}
  />

  {#if rightIcon}
    <div class="absolute inset-y-0 right-0 flex items-center pr-3 pointer-events-none text-base-content/50">
      <span data-svelte-icon={rightIcon}></span>
    </div>
  {/if}
</div>