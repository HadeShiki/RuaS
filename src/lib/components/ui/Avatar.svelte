<!-- Avatar Component -->
<script lang="ts">
  import type { AvatarProps } from '$lib/types';

  let {
    src,
    alt,
    name,
    size = 'md',
    status,
    shape = 'circle',
    class: className,
    id,
    'data-testid': testId,
  }: AvatarProps = $props();

  const sizeClasses: Record<NonNullable<AvatarProps['size']>, string> = {
    xs: 'w-6 h-6 text-xs',
    sm: 'w-8 h-8 text-sm',
    md: 'w-10 h-10 text-base',
    lg: 'w-12 h-12 text-lg',
    xl: 'w-16 h-16 text-xl',
  };

  const statusSizeClasses: Record<NonNullable<AvatarProps['size']>, string> = {
    xs: 'w-2 h-2',
    sm: 'w-2.5 h-2.5',
    md: 'w-3 h-3',
    lg: 'w-3.5 h-3.5',
    xl: 'w-4 h-4',
  };

  const statusClasses: Record<NonNullable<AvatarProps['status']>, string> = {
    online: 'bg-success',
    offline: 'bg-base-content/30',
    busy: 'bg-error',
    away: 'bg-warning',
  };

  const initials = $derived(
    name
      ? name
          .split(' ')
          .map(part => part[0])
          .join('')
          .toUpperCase()
          .slice(0, 2)
      : ''
  );
</script>

<div
  class="relative inline-flex {sizeClasses[size]} {shape === 'circle' ? 'rounded-full' : 'rounded-lg'} overflow-hidden bg-base-300 {className ?? ''}"
  {id}
  data-testid={testId}
>
  {#if src}
    <img {src} alt={alt ?? name ?? 'Avatar'} class="w-full h-full object-cover" />
  {:else if name}
    <div class="w-full h-full flex items-center justify-center font-semibold text-base-content select-none">
      {initials}
    </div>
  {:else}
    <div class="w-full h-full flex items-center justify-center text-base-content/50">
      <svg class="w-1/2 h-1/2" fill="none" stroke="currentColor" viewBox="0 0 24 24" aria-hidden="true">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" />
      </svg>
    </div>
  {/if}

  {#if status}
    <span
      class="absolute bottom-0 right-0 block border-2 border-base-100 rounded-full {statusSizeClasses[size]} {statusClasses[status]}"
      aria-label={status}
    ></span>
  {/if}
</div>
