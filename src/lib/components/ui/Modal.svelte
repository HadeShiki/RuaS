<!-- Modal Component -->
<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { fly, fade } from 'svelte/transition';
  import type { ModalProps } from '$lib/types';
  import Icon from './Icon.svelte';
  import Button from './Button.svelte';
  
  let {
    isOpen = false,
    onClose,
    title,
    description,
    size = 'md',
    closeOnOverlayClick = true,
    closeOnEscape = true,
    class: className,
    id,
    'data-testid': testId,
  } = $props();

  const sizeClasses = {
    sm: 'max-w-sm',
    md: 'max-w-md',
    lg: 'max-w-lg',
    xl: 'max-w-xl',
    full: 'max-w-4xl',
  };

  function handleOverlayClick(event: MouseEvent) {
    if (closeOnOverlayClick && event.target === event.currentTarget) {
      onClose?.();
    }
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (closeOnEscape && event.key === 'Escape') {
      onClose?.();
    }
  }

  onMount(() => {
    if (isOpen) {
      document.body.style.overflow = 'hidden';
      window.addEventListener('keydown', handleKeyDown);
    }
  });

  onDestroy(() => {
    document.body.style.overflow = '';
    window.removeEventListener('keydown', handleKeyDown);
  });

  $effect(() => {
    if (isOpen) {
      document.body.style.overflow = 'hidden';
    } else {
      document.body.style.overflow = '';
    }
  });
</script>

{#if isOpen}
<div
  class="fixed inset-0 z-[500] flex items-center justify-center p-4 animate-fade-in"
  {id}
  data-testid={testId}
  onclick={handleOverlayClick}
  role="dialog"
  aria-modal="true"
  aria-labelledby={title ? 'modal-title' : undefined}
  aria-describedby={description ? 'modal-description' : undefined}
>
  <div
    class="fixed inset-0 bg-black/50 backdrop-blur-sm animate-fade-in"
    aria-hidden="true"
  ></div>

  <div
    class="relative w-full {sizeClasses[size]} bg-base-100 rounded-2xl shadow-xl border border-base-300 overflow-hidden animate-scale-in"
    role="document"
  >
    {#if title || description}
      <div class="flex items-start justify-between p-6 border-b border-base-300">
        <div>
          {#if title}
            <h2 id="modal-title" class="text-lg font-semibold text-base-content">{title}</h2>
          {/if}
          {#if description}
            <p id="modal-description" class="text-sm text-base-content/70 mt-1">{description}</p>
          {/if}
        </div>
        <button
          class="btn btn-ghost btn-sm btn-circle text-base-content/50 hover:text-base-content hover:bg-base-200 transition-colors"
          onclick={onClose}
          aria-label="Close modal"
        >
          <Icon name="x" class="w-5 h-5" />
        </button>
      </div>
    {/if}

    <div class="p-6">
      <slot />
    </div>
  </div>
</div>
{/if}