<!-- Sidebar Component -->
<script lang="ts">
  import type { SidebarProps } from '$lib/types';
  import Icon from './Icon.svelte';
  import Badge from './Badge.svelte';

  let {
    isOpen = false,
    onClose,
    sections = [],
    activeSection = '',
    onSectionChange,
    class: className,
    id,
    'data-testid': testId,
  }: SidebarProps = $props();
</script>

{#if isOpen}
  <div
    class="fixed inset-0 z-[400] bg-black/50 backdrop-blur-sm lg:hidden"
    onclick={() => onClose?.()}
    aria-hidden="true"
  ></div>
{/if}

<aside
  class="fixed inset-y-0 left-0 z-[500] w-64 bg-base-100 border-r border-base-300 flex flex-col transform transition-transform duration-200 ease-out lg:relative lg:translate-x-0 {isOpen ? 'translate-x-0' : '-translate-x-full'} {className ?? ''}"
  {id}
  data-testid={testId}
  aria-label="Main navigation"
>
  <div class="flex items-center justify-between h-16 px-4 border-b border-base-300 lg:hidden">
    <span class="font-semibold text-base-content">RuaS</span>
    <button type="button" class="btn btn-ghost btn-sm btn-circle" onclick={() => onClose?.()} aria-label="Close sidebar">
      <Icon name="x" class="w-5 h-5" />
    </button>
  </div>

  <nav class="flex-1 overflow-y-auto p-4 space-y-6" aria-label="Sections">
    {#each sections as section (section.id)}
      <div>
        {#if section.children && section.children.length > 0}
          <button
            type="button"
            class="flex items-center gap-3 w-full px-3 py-2 text-sm font-medium text-base-content/70 hover:text-base-content hover:bg-base-200 rounded-lg transition-colors"
            onclick={() => onSectionChange?.(section.id)}
            aria-expanded={activeSection === section.id}
          >
            <Icon name={section.icon} class="w-5 h-5 flex-shrink-0" />
            <span class="flex-1 truncate text-left">{section.label}</span>
            {#if section.badge !== undefined}
              <Badge variant="primary" size="sm">{section.badge}</Badge>
            {/if}
            <Icon name={activeSection === section.id ? 'chevron-up' : 'chevron-down'} class="w-4 h-4 text-base-content/50" />
          </button>

          {#if activeSection === section.id}
            <div class="mt-1 space-y-1">
              {#each section.children as item (item.id)}
                <button
                  type="button"
                  class="flex items-center gap-3 w-full px-3 py-2 text-sm rounded-lg transition-colors {item.disabled ? 'opacity-50 cursor-not-allowed' : activeSection === item.id ? 'bg-primary/10 text-primary' : 'text-base-content/70 hover:text-base-content hover:bg-base-200'}"
                  disabled={item.disabled}
                  onclick={() => {
                    if (!item.disabled) onSectionChange?.(item.id);
                  }}
                  aria-current={activeSection === item.id ? 'page' : undefined}
                >
                  {#if item.icon}
                    <Icon name={item.icon} class="w-4 h-4 flex-shrink-0" />
                  {/if}
                  <span class="flex-1 truncate text-left">{item.label}</span>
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
            class="flex items-center gap-3 w-full px-3 py-2 text-sm font-medium rounded-lg transition-colors {section.disabled ? 'opacity-50 cursor-not-allowed' : activeSection === section.id ? 'bg-primary/10 text-primary' : 'text-base-content/70 hover:text-base-content hover:bg-base-200'}"
            disabled={section.disabled}
            onclick={() => onSectionChange?.(section.id)}
            aria-current={activeSection === section.id ? 'page' : undefined}
          >
            <Icon name={section.icon} class="w-5 h-5 flex-shrink-0" />
            <span class="flex-1 truncate text-left">{section.label}</span>
            {#if section.badge !== undefined}
              <Badge variant="primary" size="sm">{section.badge}</Badge>
            {/if}
          </button>
        {/if}
      </div>
    {/each}
  </nav>
</aside>
