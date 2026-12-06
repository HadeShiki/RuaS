<!-- Toast Component -->
<script lang="ts">
  import { onMount } from 'svelte';
  import type { ToastProps } from '$lib/types';
  import { fly, fade } from 'svelte/transition';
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
  } = $props();

  const icons = {
    info: 'info',
    success: 'check-circle',
    warning: 'alert-triangle',
    error: 'x-circle',
  };

  const colors = {
    info: 'toast-info',
    success: 'toast-success',
    warning: 'toast-warning',
    error: 'toast-error',
  };

  let visible = true;

  onMount(() => {
    if (duration !== 0 && duration > 0) {
      setTimeout(() => {
        visible = false;
        setTimeout(() => onClose?.(), 200);
      }, duration);
    }
  });

  function handleClose() {
    visible = false;
    setTimeout(() => onClose?.(), 200);
  }

  function handleActionClick() {
    action?.onClick?.();
    handleClose();
  }
</script>

{#if visible}
<div
  class="toast animate-slide-in-right {colors[type]} {className ?? ''}"
  {id}
  data-testid={testId}
  role="alert"
  aria-live="polite"
  transition:fly={{ y: 100, duration: 200 }}
  transition:fade={{ duration: 150 }}
>
  <div class="flex items-start gap-3">
    <div class="flex-shrink-0 mt-0.5">
      <Icon name={icons[type]} class="w-5 h-5" />
    </div>
    
    <div class="flex-1 min-w-0">
      <p class="font-medium text-base-content">{title}</p>
      {#if message}
        <p class="text-sm text-base-content/80 mt-0.5">{message}</p>
      {/if}
    </div>
    
    {#if action}
      <button
        class="btn btn-ghost btn-sm btn-circle text-base-content hover:bg-base-content/10"
        onclick={handleActionClick}
      >
        {action.label}
      </button>
    {/if}
    
    <button
      class="btn btn-ghost btn-xs btn-circle text-base-content/50 hover:text-base-content"
      onclick={handleClose}
      aria-label="Dismiss"
    >
      <Icon name="x" class="w-4 h-4" />
    </button>
  </div>
</div>
{/if}