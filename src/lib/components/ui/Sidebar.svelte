<!-- Sidebar Component -->
<script lang="ts">
  import { fly } from 'svelte/transition';
  import type { SidebarProps, SidebarSection, SidebarItem } from '$lib/types';
  import Icon from './Icon.svelte';
  import Badge from './Badge.svelte';
  
  let {
    isOpen = false,
    onClose,
    sections = [],
    activeSection,
    onSectionChange,
    class: className,
    id,
    'data-testid': testId,
  } = $props();

  function handleSectionClick(sectionId: string) {
    onSectionChange?.(sectionId);
  }

  function handleItemClick(itemId: string) {
    onSectionChange?.(itemId);
  }
</script>

<!-- Overlay -->
{#if isOpen}
  <div
    class="fixed inset-0 z-[400] bg-black/50 backdrop-blur-sm animate-fade-in lg:hidden"
    onclick={onClose}
    aria-hidden="true"
  ></div>
{/if}

<!-- Sidebar -->
<aside
  class="fixed inset-y-0 left-0 z-[500] w-64 bg-base-100 border-r border-base-300 flex flex-col transform transition-transform duration-200 ease-out lg:relative lg:translate-x-0 {isOpen ? 'translate-x-0' : '-translate-x-full'} {className ?? ''}"
  {id}
  data-testid={testId}
  role="navigation"
  aria-label="Main navigation"
>
  <!-- Header -->
  <div class="flex items-center justify-between h-16 px-4 border-b border-base-300 lg:hidden">
    <slot name="header">
      <span class="font-semibold text-base-content">RuaS</span>
    </slot>
    <button
      class="btn btn-ghost btn-sm btn-circle"
      onclick={onClose}
      aria-label="Close sidebar"
    >
      <Icon name="x" class="w-5 h-5" />
    </button>
  </div>

  <!-- Navigation -->
  <nav class="flex-1 overflow-y-auto p-4 space-y-6" aria-label="Sections">
    {#each sections as section (section.id)}
      <div>
        {#if section.children && section.children.length > 0}
          <button
            type="button"
            class="flex items-center gap-3 w-full px-3 py-2 text-sm font-medium text-base-content/70 hover:text-base-content hover:bg-base-200 rounded-lg transition-colors"
            onclick={() => handleSectionClick(section.id)}
            aria-expanded={activeSection === section.id}
          >
            <Icon name={section.icon} class="w-5 h-5 flex-shrink-0" />
            <span class="flex-1 truncate">{section.label}</span>
            {#if section.badge !== undefined}
              <Badge variant="primary" size="sm">{section.badge}</Badge>
            {/if}
            <Icon name={activeSection === section.id ? 'chevron-up' : 'chevron-down'} class="w-4 h-4 text-base-content/50 transition-transform duration-180" />
          </button>

          {#if activeSection === section.id && section.children}
            <div class="mt-1 space-y-1 animate-slide-in-top">
              {#each section.children as item (item.id)}
                <button
                  type="button"
                  class="flex items-center gap-3 w-full px-3 py-2 text-sm rounded-lg transition-colors {item.disabled ? 'opacity-50 cursor-not-allowed' : (activeSection === item.id ? 'bg-primary/10 text-primary' : 'text-base-content/70 hover:text-base-content hover:bg-base-200')}"
                  disabled={item.disabled}
                  onclick={() => { if (!item.disabled) handleItemClick(item.id); }}
                  aria-current={activeSection === item.id ? 'page' : undefined}
                >
                  {#if item.icon}
                    <Icon name={item.icon} class="w-4 h-4 flex-shrink-0" />
                  {/if}
                  <span class="flex-1 truncate">{item.label}</span>
                  {#if item.badge !== undefined}
                    <Badge variant="neutral" size="sm">{item.badge}</Badge>
                  {/if}
                </button>
              {/each}
            </div>
          {/if}
        {:else}
          <button
            type="button"
            class="flex items-center gap-3 w-full px-3 py-2 text-sm font-medium rounded-lg transition-colors {item.disabled ? 'opacity-50 cursor-not-allowed' : (activeSection === section.id ? 'bg-primary/10 text-primary' : 'text-base-content/70 hover:text-base-content hover:bg-base-200')}"
            disabled={section.disabled}
            onclick={() => handleSectionClick(section.id)}
            aria-current={activeSection === section.id ? 'page' : undefined}
          >
            <Icon name={section.icon} class="w-5 h-5 flex-shrink-0" />
            <span class="flex-1 truncate">{section.label}</span>
            {#if section.badge !== undefined}
              <Badge variant="primary" size="sm">{section.badge}</Badge>
            {/if}
          </button>
        {/if}
      </div>
    {/each}
  </nav>

  <!-- Footer -->
  <div class="p-4 border-t border-base-300 lg:hidden">
    <slot name="footer" />
  </div>
</aside>