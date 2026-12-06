<!-- Progress Component -->
<script lang="ts">
  import type { ProgressProps } from '$lib/types';
  
  let {
    value = 0,
    max = 100,
    variant = 'default',
    size = 'md',
    showLabel = false,
    label,
    indeterminate = false,
    class: className,
    id,
    'data-testid': testId,
    ...restProps
  } = $props();

  const percentage = max > 0 ? Math.min(100, Math.max(0, (value / max) * 100)) : 0;

  const variantClasses = {
    default: '',
    success: 'bg-success',
    warning: 'bg-warning',
    error: 'bg-error',
  };

  const sizeClasses = {
    sm: 'h-1',
    md: 'h-2',
    lg: 'h-3',
  };
</script>

<div class="w-full {className ?? ''}" {id} data-testid={testId} {...restProps}>
  <div class="relative w-full {sizeClasses[size]} bg-base-300 rounded-full overflow-hidden">
    {#if indeterminate}
      <div
        class="absolute inset-0 {variantClasses[variant] || 'bg-primary'} animate-shimmer"
        style="background: linear-gradient(90deg, var(--color-surface-2) 25%, var(--color-surface-3) 50%, var(--color-surface-2) 75%); background-size: 200% 100%;"
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={percentage}
        aria-label={label ?? 'Loading'}
      ></div>
    {:else}
      <div
        class="h-full {variantClasses[variant] || 'bg-primary'} rounded-full transition-all duration-300 ease-out"
        style="width: {percentage}%"
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={percentage}
        aria-label={label ?? 'Progress'}
      ></div>
    {/if}
  </div>
  
  {#if showLabel || label}
    <div class="flex justify-between mt-1 text-xs text-base-content/70">
      <span>{label ?? 'Progress'}</span>
      <span>{indeterminate ? 'Loading...' : Math.round(percentage)}%</span>
    </div>
  {/if}
</div>