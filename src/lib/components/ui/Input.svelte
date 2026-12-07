<!-- Input Component -->
<script lang="ts">
  import type { InputProps } from '$lib/types';
  import Icon from './Icon.svelte';

  let {
    type = 'text',
    placeholder,
    value = '',
    disabled = false,
    required = false,
    readonly = false,
    error = false,
    success = false,
    leftIcon,
    rightIcon,
    onChange,
    onBlur,
    onFocus,
    onKeyDown,
    class: className,
    style,
    id,
    'data-testid': testId,
  }: InputProps = $props();

  function handleInput(event: Event) {
    onChange?.((event.currentTarget as HTMLInputElement).value);
  }
</script>

<div class="relative {className ?? ''}">
  {#if leftIcon}
    <span class="absolute inset-y-0 left-0 flex items-center pl-3 text-base-content/50" aria-hidden="true">
      <Icon name={leftIcon} class="w-4 h-4" />
    </span>
  {/if}

  <input
    {type}
    {placeholder}
    {value}
    {disabled}
    {required}
    {readonly}
    {id}
    {style}
    data-testid={testId}
    aria-invalid={error}
    class="input input-bordered w-full {error ? 'input-error' : ''} {success ? 'input-success' : ''} {leftIcon ? 'pl-10' : ''} {rightIcon ? 'pr-10' : ''}"
    oninput={handleInput}
    onblur={() => onBlur?.()}
    onfocus={() => onFocus?.()}
    onkeydown={event => onKeyDown?.(event)}
  />

  {#if rightIcon}
    <span class="absolute inset-y-0 right-0 flex items-center pr-3 text-base-content/50" aria-hidden="true">
      <Icon name={rightIcon} class="w-4 h-4" />
    </span>
  {/if}
</div>
