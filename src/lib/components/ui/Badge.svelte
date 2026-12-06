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
    $$restProps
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
  {...$$restProps}
>
  {#if dot}
    <span class="badge-dot" aria-hidden="true"></span>
  {/if}
  <slot />
</span>

<style>
  .badge-dot {
    @apply w-1.5 h-1.5 rounded-full bg-current opacity-70 me-1.5;
  }
</style>