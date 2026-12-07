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

  // Smooth, continuous 3D tilt driven by the pointer position.
  // Continuous rotation (no discrete 9-zone snapping) + shine sweep + outline
  // highlight, while never overlaying invisible hit-targets, so buttons stay clickable.
  let rx = $state(0);
  let ry = $state(0);
  let hovering = $state(false);
  let shine = $state('50% 50%');

  function handleMove(event: MouseEvent) {
    const el = event.currentTarget as HTMLElement | null;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const px = (event.clientX - rect.left) / rect.width; // 0..1
    const py = (event.clientY - rect.top) / rect.height; // 0..1
    const max = 8;
    ry = (px - 0.5) * (max * 2);
    rx = (0.5 - py) * (max * 2);
    shine = `${Math.round(px * 100)}% ${Math.round(py * 100)}%`;
    hovering = true;
  }

  function handleLeave() {
    rx = 0;
    ry = 0;
    hovering = false;
  }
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
  <div
    class="tilt-card w-full"
    role="presentation"
    style="perspective: 900px; transform-style: preserve-3d; will-change: transform;"
    onmousemove={handleMove}
    onmouseleave={handleLeave}
  >
    <div
      class="tilt-inner relative w-full overflow-hidden"
      style="--shine: {shine}; transform: perspective(900px) rotateX({rx}deg) rotateY({ry}deg) scale({hovering ? 1.02 : 1}); outline: 0.5px solid {hovering ? 'rgba(255,255,255,0.07)' : 'transparent'}; outline-offset: -1px; transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1), scale 180ms cubic-bezier(0.22, 1, 0.36, 1), outline-color 200ms ease-out; will-change: transform;"
    >
      <div
        class="tilt-shine pointer-events-none absolute inset-0 z-10 overflow-hidden rounded-[inherit]"
        style="opacity: {hovering ? 1 : 0}; filter: blur(0.75rem); transform: translate(var(--shine)) scale(5); transform-origin: center; width: 33.3333%; height: 33.3333%; background-image: radial-gradient(circle, rgba(255,255,255,0.2) 10%, transparent 50%); transition: opacity 400ms ease-out, transform 400ms ease-out;"
        aria-hidden="true"
      ></div>
      {@render cardBody()}
    </div>
  </div>
{:else}
  {@render cardBody()}
{/if}