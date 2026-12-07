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
  }: ProgressProps = $props();

  const percentage = $derived(max > 0 ? Math.min(100, Math.max(0, (value / max) * 100)) : 0);

  const variantClasses: Record<NonNullable<ProgressProps['variant']>, string> = {
    default: 'bg-primary',
    success: 'bg-success',
    warning: 'bg-warning',
    error: 'bg-error',
  };

  const sizeClasses: Record<NonNullable<ProgressProps['size']>, string> = {
    sm: 'h-1',
    md: 'h-2',
    lg: 'h-3',
  };
</script>

<div class="w-full {className ?? ''}" {id} data-testid={testId}>
  <div class="relative w-full {sizeClasses[size]} bg-base-300 rounded-full overflow-hidden">
    {#if indeterminate}
      <div
        class="absolute inset-0 skeleton"
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-label={label ?? 'Loading'}
      ></div>
    {:else}
      <div
        class="h-full {variantClasses[variant]} rounded-full transition-all"
        style="width: {percentage}%"
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(percentage)}
        aria-label={label ?? 'Progress'}
      ></div>
    {/if}
  </div>

  {#if showLabel || label}
    <div class="flex justify-between mt-1 text-xs text-base-content/70">
      <span>{label ?? 'Progress'}</span>
      <span>{indeterminate ? 'Loading...' : `${Math.round(percentage)}%`}</span>
    </div>
  {/if}
</div>
