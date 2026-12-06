<!-- Button Component -->
<script lang="ts">
  import type { ButtonProps } from '$lib/types';
  
  let {
    variant = 'primary',
    size = 'md',
    disabled = false,
    loading = false,
    fullWidth = false,
    leftIcon,
    rightIcon,
    onClick,
    type = 'button',
    class: className,
    id,
    'data-testid': testId,
    ...restProps
  } = $props();

  const variantClasses = {
    primary: 'btn-primary',
    secondary: 'btn-secondary',
    ghost: 'btn-ghost',
    danger: 'btn-error',
    outline: 'btn-outline',
  };

  const sizeClasses = {
    xs: 'btn-xs',
    sm: 'btn-sm',
    md: 'btn-md',
    lg: 'btn-lg',
    xl: 'btn-xl',
  };

  function handleClick(event: MouseEvent) {
    if (disabled || loading) return;
    onClick?.(event);
  }
</script>

<button
  type={type}
  class="btn {variantClasses[variant]} {sizeClasses[size]} {fullWidth ? 'w-full' : ''} btn-ripple {className ?? ''}"
  {disabled}
  {loading}
  {id}
  data-testid={testId}
  onclick={handleClick}
  {...restProps}
>
  {#if loading}
    <svg class="animate-spin h-4 w-4" viewBox="0 0 24 24">
      <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" fill="none" />
      <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
    </svg>
  {:else if leftIcon}
    <span class="btn-icon" data-svelte-icon={leftIcon}></span>
  {/if}
  
  <span class="btn-text"><slot /></span>
  
  {#if rightIcon && !loading}
    <span class="btn-icon" data-svelte-icon={rightIcon}></span>
  {/if}
</button>

<style>
  .btn-icon {
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .btn-icon svg {
    width: 1rem;
    height: 1rem;
  }
</style>