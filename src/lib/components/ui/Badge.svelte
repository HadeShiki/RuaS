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
    children,
  }: BadgeProps = $props();

  const variantClasses: Record<NonNullable<BadgeProps['variant']>, string> = {
    primary: 'badge-primary',
    success: 'badge-success',
    warning: 'badge-warning',
    error: 'badge-error',
    neutral: 'badge-neutral',
  };

  const sizeClasses: Record<NonNullable<BadgeProps['size']>, string> = {
    sm: 'badge-sm',
    md: '',
    lg: 'badge-lg',
  };
</script>

<span
  class="badge {variantClasses[variant]} {sizeClasses[size]} {className ?? ''}"
  {id}
  data-testid={testId}
>
  {#if dot}
    <span class="inline-block w-1.5 h-1.5 rounded-full bg-current opacity-70" aria-hidden="true"></span>
  {/if}
  {@render children?.()}
</span>
