<!-- Badge Component -->
<script lang="ts">
  import type { BadgeProps } from '$lib/types';
  
  let {
    variant = 'neutral',
    size = 'md',
    dot = false,
    class: className,
    id,
    'data-testid': testId,
    ...restProps
  } = $props();

  const variantClasses = {
    primary: 'badge-primary',
    success: 'badge-success',
    warning: 'badge-warning',
    error: 'badge-error',
    neutral: 'badge-neutral',
  };

  const sizeClasses = {
    sm: 'badge-sm',
    md: '',
    lg: 'badge-lg',
  };
</script>

<span
  class="badge {variantClasses[variant]} {sizeClasses[size]} {className ?? ''}"
  {id}
  data-testid={testId}
  {...restProps}
>
  {#if dot}
    <span class="badge-dot" aria-hidden="true"></span>
  {/if}
  <slot />
</span>

<style>
  .badge-dot {
    width: 0.375rem;
    height: 0.375rem;
    border-radius: 9999px;
    background-color: currentColor;
    opacity: 0.7;
    margin-inline-end: 0.375rem;
  }
</style>