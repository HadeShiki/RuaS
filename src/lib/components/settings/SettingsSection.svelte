<!-- Settings Section Component -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '$lib/components/ui/Icon.svelte';

  let {
    title,
    description,
    icon,
    class: className,
    children,
  }: {
    title: string;
    description?: string;
    icon?: string;
    class?: string;
    children?: Snippet;
  } = $props();
</script>

<section class="space-y-6 {className ?? ''}">
  <div class="flex items-start gap-3">
    {#if icon}
      <div class="p-2 rounded-xl bg-primary/10 text-primary flex-shrink-0" aria-hidden="true">
        <Icon name={icon} class="w-5 h-5" />
      </div>
    {/if}
    <div>
      <h2 class="text-lg font-semibold text-base-content">{title}</h2>
      {#if description}
        <p class="text-sm text-base-content/70 mt-1">{description}</p>
      {/if}
    </div>
  </div>
  <div class="space-y-4 sm:ml-10">
    {@render children?.()}
  </div>
</section>
