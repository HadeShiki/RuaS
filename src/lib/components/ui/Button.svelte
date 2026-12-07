<!-- Button Component -->
<script lang="ts">
  import type { ButtonProps } from '$lib/types';
  import Icon from './Icon.svelte';

  let {
    variant = 'primary',
    size = 'md',
    disabled = false,
    loading = false,
    fullWidth = false,
    leftIcon,
    rightIcon,
    onclick,
    type = 'button',
    class: className,
    style,
    id,
    'data-testid': testId,
    'aria-label': ariaLabel,
    children,
  }: ButtonProps = $props();

  const variantClasses: Record<NonNullable<ButtonProps['variant']>, string> = {
    primary: 'btn-primary',
    secondary: 'btn-secondary',
    ghost: 'btn-ghost',
    danger: 'btn-error',
    outline: 'btn-outline',
  };

  const sizeClasses: Record<NonNullable<ButtonProps['size']>, string> = {
    xs: 'btn-xs',
    sm: 'btn-sm',
    md: 'btn-md',
    lg: 'btn-lg',
    xl: 'btn-xl',
  };

  function handleClick(event: MouseEvent) {
    if (disabled || loading) return;
    onclick?.(event);
  }
</script>

<button
  {type}
  class="btn {variantClasses[variant]} {sizeClasses[size]} {fullWidth ? 'w-full' : ''} {className ?? ''}"
  {disabled}
  {id}
  {style}
  data-testid={testId}
  aria-label={ariaLabel}
  aria-busy={loading}
  onclick={handleClick}
>
  {#if loading}
    <span class="loading loading-spinner loading-sm" aria-hidden="true"></span>
  {:else if leftIcon}
    <Icon name={leftIcon} class="w-4 h-4 flex-shrink-0" />
  {/if}

  <span class="inline-flex items-center gap-2">{@render children?.()}</span>

  {#if rightIcon && !loading}
    <Icon name={rightIcon} class="w-4 h-4 flex-shrink-0" />
  {/if}
</button>
