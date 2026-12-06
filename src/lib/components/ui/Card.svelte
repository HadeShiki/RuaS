<!-- Card Component -->
<script lang="ts">
  import type { CardProps } from '$lib/types';
  
  let {
    variant = 'default',
    padding = 'md',
    onClick,
    class: className,
    id,
    'data-testid': testId,
    ...restProps
  } = $props();

  const variantClasses = {
    default: 'card bg-base-100 border-base-300',
    interactive: 'card bg-base-100 border-base-300 cursor-pointer hover:border-primary hover:shadow-lg hover:shadow-primary/10 transition-all duration-180',
    elevated: 'card bg-base-100 border-base-300 shadow-xl',
  };

  const paddingClasses = {
    none: '',
    sm: 'p-4',
    md: 'p-6',
    lg: 'p-8',
  };
</script>

<div
  class="{variantClasses[variant]} {paddingClasses[padding]} {className ?? ''}"
  {id}
  data-testid={testId}
  onclick={onClick}
  {...restProps}
>
  <slot />
</div>