<!-- Tabs Component -->
<script lang="ts">
  import type { TabsProps } from '$lib/types';
  import Icon from './Icon.svelte';
  import Badge from './Badge.svelte';

  let {
    tabs = [],
    activeTab = '',
    onChange,
    variant = 'line',
    class: className,
    id,
    'data-testid': testId,
  }: TabsProps = $props();

  const containerClasses: Record<NonNullable<TabsProps['variant']>, string> = {
    line: 'border-b border-base-300',
    enclosed: 'bg-base-200 rounded-lg p-1',
    soft: 'bg-transparent',
  };

  function tabClasses(tabId: string, disabled?: boolean): string {
    const active = tabId === activeTab;

    if (variant === 'enclosed') {
      return `rounded-md ${active ? 'bg-base-100 text-primary shadow-sm' : 'text-base-content/60 hover:text-base-content hover:bg-base-300/50'}`;
    }

    if (variant === 'soft') {
      return `rounded-lg ${active ? 'bg-primary/10 text-primary' : 'text-base-content/60 hover:text-base-content hover:bg-base-200/60'}`;
    }

    return `border-b-2 -mb-px ${active ? 'border-primary text-primary' : 'border-transparent text-base-content/60 hover:text-base-content hover:border-base-300'}`;
  }
</script>

<div class="tabs {containerClasses[variant]} {className ?? ''}" {id} data-testid={testId} role="tablist">
  <div class="flex gap-1 overflow-x-auto">
    {#each tabs as tab (tab.id)}
      <button
        type="button"
        role="tab"
        aria-selected={tab.id === activeTab}
        class="flex items-center gap-2 px-4 py-2.5 font-medium text-sm whitespace-nowrap transition-colors {tabClasses(tab.id)} {tab.disabled ? 'opacity-50 cursor-not-allowed' : ''}"
        disabled={tab.disabled}
        onclick={() => {
          if (!tab.disabled) onChange?.(tab.id);
        }}
      >
        {#if tab.icon}
          <Icon name={tab.icon} class="w-4 h-4 flex-shrink-0" />
        {/if}
        <span>{tab.label}</span>
        {#if tab.badge !== undefined}
          <Badge variant="primary" size="sm">{tab.badge}</Badge>
        {/if}
      </button>
    {/each}
  </div>
</div>
