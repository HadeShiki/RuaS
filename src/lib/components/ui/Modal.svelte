<!-- Modal Component -->
<script lang="ts">
  import type { ModalProps } from '$lib/types';
  import Icon from './Icon.svelte';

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
    children,
  }: ModalProps = $props();

  const sizeClasses: Record<NonNullable<ModalProps['size']>, string> = {
    sm: 'max-w-sm',
    md: 'max-w-md',
    lg: 'max-w-lg',
    xl: 'max-w-xl',
    full: 'max-w-4xl',
  };

  function handleKeyDown(event: KeyboardEvent) {
    if (isOpen && closeOnEscape && event.key === 'Escape') {
      onClose?.();
    }
  }

  function handleBackdrop() {
    if (closeOnOverlayClick) onClose?.();
  }

  $effect(() => {
    if (typeof document === 'undefined') return;
    document.body.style.overflow = isOpen ? 'hidden' : '';
    return () => {
      document.body.style.overflow = '';
    };
  });
</script>

<svelte:window onkeydown={handleKeyDown} />

{#if isOpen}
  <div
    class="fixed inset-0 z-[500] flex items-center justify-center p-4"
    {id}
    data-testid={testId}
  >
    <button
      type="button"
      class="absolute inset-0 w-full h-full bg-black/50 backdrop-blur-sm cursor-default"
      tabindex="-1"
      aria-label="Close modal"
      onclick={handleBackdrop}
    ></button>

    <div
      class="relative w-full {sizeClasses[size]} bg-base-100 rounded-2xl shadow-xl border border-base-300 overflow-hidden animate-scale-in {className ?? ''}"
      role="dialog"
      aria-modal="true"
      aria-labelledby={title ? 'modal-title' : undefined}
      aria-describedby={description ? 'modal-description' : undefined}
      tabindex={-1}
    >
      {#if title || description}
        <div class="flex items-start justify-between gap-4 p-6 border-b border-base-300">
          <div>
            {#if title}
              <h2 id="modal-title" class="text-lg font-semibold text-base-content">{title}</h2>
            {/if}
            {#if description}
              <p id="modal-description" class="text-sm text-base-content/70 mt-1">{description}</p>
            {/if}
          </div>
          <button
            type="button"
            class="btn btn-ghost btn-sm btn-circle text-base-content/50"
            onclick={() => onClose?.()}
            aria-label="Close modal"
          >
            <Icon name="x" class="w-5 h-5" />
          </button>
        </div>
      {/if}

      <div class="p-6">
        {@render children?.()}
      </div>
    </div>
  </div>
{/if}
