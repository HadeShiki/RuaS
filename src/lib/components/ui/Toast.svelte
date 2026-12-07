<!-- Toast Component -->
<script lang="ts">
  import type { ToastProps } from '$lib/types';
  import { fly } from 'svelte/transition';
  import Icon from './Icon.svelte';

  let {
    type = 'info',
    title,
    message,
    duration = 5000,
    onClose,
    action,
    class: className,
    id,
    'data-testid': testId,
  }: ToastProps = $props();

  const icons: Record<ToastProps['type'], string> = {
    info: 'info',
    success: 'check-circle',
    warning: 'alert-triangle',
    error: 'x-circle',
  };

  const colors: Record<ToastProps['type'], string> = {
    info: 'border-info/30 bg-info/10',
    success: 'border-success/30 bg-success/10',
    warning: 'border-warning/30 bg-warning/10',
    error: 'border-error/30 bg-error/10',
  };

  let visible = $state(true);

  $effect(() => {
    if (!duration || duration <= 0) return;

    const hideTimer = setTimeout(() => {
      visible = false;
      setTimeout(() => onClose?.(), 200);
    }, duration);

    return () => clearTimeout(hideTimer);
  });

  function close() {
    visible = false;
    setTimeout(() => onClose?.(), 200);
  }
</script>

{#if visible}
  <div
    class="alert {colors[type]} border shadow-lg animate-slide-in-right {className ?? ''}"
    {id}
    data-testid={testId}
    role="alert"
    aria-live="polite"
    transition:fly={{ y: 24, duration: 180 }}
  >
    <Icon name={icons[type]} class="w-5 h-5 flex-shrink-0" />

    <div class="flex-1 min-w-0">
      <p class="font-medium text-base-content">{title}</p>
      {#if message}
        <p class="text-sm text-base-content/80 mt-0.5">{message}</p>
      {/if}
    </div>

    {#if action}
      <button class="btn btn-ghost btn-sm" onclick={() => { action.onClick(); close(); }}>
        {action.label}
      </button>
    {/if}

    <button class="btn btn-ghost btn-xs btn-circle" onclick={close} aria-label="Dismiss">
      <Icon name="x" class="w-4 h-4" />
    </button>
  </div>
{/if}
