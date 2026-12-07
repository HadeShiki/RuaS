<!-- Card Component -->
<script lang="ts">
  import type { CardProps } from '$lib/types';

  let {
    variant = 'default',
    padding = 'md',
    onclick,
    tilt = false,
    class: className,
    style,
    id,
    'data-testid': testId,
    children,
  }: CardProps = $props();

  const variantClasses: Record<NonNullable<CardProps['variant']>, string> = {
    default: 'bg-base-100 border-base-300',
    interactive:
      'bg-base-100 border-base-300 cursor-pointer hover:border-primary hover:shadow-lg hover:shadow-primary/10 transition-all',
    elevated: 'bg-base-100 border-base-300 shadow-xl',
  };

  const paddingClasses: Record<NonNullable<CardProps['padding']>, string> = {
    none: '',
    sm: 'p-4',
    md: 'p-6',
    lg: 'p-8',
  };

  const classes = $derived(
    `card border ${variantClasses[variant]} ${paddingClasses[padding]} ${onclick ? 'text-left w-full' : ''} ${className ?? ''}`,
  );
</script>

{#snippet cardBody()}
  {#if onclick}
    <button type="button" class={classes} {style} {id} {onclick} data-testid={testId}>
      {@render children?.()}
    </button>
  {:else}
    <div class={classes} {style} {id} data-testid={testId}>
      {@render children?.()}
    </div>
  {/if}
{/snippet}

{#if tilt}
  <div class="hover-3d hover-3d-soft w-full">
    {@render cardBody()}
    {#each Array(8) as _, index (index)}
      <div aria-hidden="true"></div>
    {/each}
  </div>
{:else}
  {@render cardBody()}
{/if}
