<!-- Tabs Component -->
<script lang="ts">
  import type { TabsProps, Tab } from '$lib/types';
  import { spring } from 'svelte/motion';
  
  let {
    tabs = [],
    activeTab,
    onChange,
    variant = 'line',
    class: className,
    id,
    'data-testid': testId,
  } = $props();

  const variantClasses = {
    line: 'border-b border-base-300',
    enclosed: 'bg-base-200 rounded-lg p-1',
    soft: 'bg-transparent',
  };

  const tabVariantClasses = {
    line: 'border-b-2 -mb-px {active ? "border-primary text-primary" : "border-transparent text-base-content/50 hover:text-base-content hover:border-base-300"}',
    enclosed: '{active ? "bg-base-100 text-primary shadow-sm" : "text-base-content/50 hover:text-base-content hover:bg-base-300/50"} rounded-md',
    soft: '{active ? "bg-primary/10 text-primary" : "text-base-content/50 hover:text-base-content hover:bg-base-200/50"} rounded-lg',
  };

  let indicatorStyle = '';
  
  $: {
    if (variant === 'line') {
      const activeIndex = tabs.findIndex(t => t.id === activeTab);
      if (activeIndex >= 0) {
        // This would need DOM measurement in a real implementation
      }
    }
  }
</script>

<div class="tabs {variantClasses[variant]} {className ?? ''}" {id} data-testid={testId} role="tablist">
  <div class="flex gap-1 {variant === 'enclosed' ? 'p-1' : ''} overflow-x-auto">
    {#each tabs as tab (tab.id)}
      <button
        type="button"
        role="tab"
        aria-selected={tab.id === activeTab}
        aria-controls={`${tab.id}-panel`}
        id={`${tab.id}-trigger`}
        class="flex items-center gap-2 px-4 py-2.5 font-medium text-sm whitespace-nowrap transition-all duration-180 ease-out focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-base-100 {tab.disabled ? 'opacity-50 cursor-not-allowed' : ''} {tabVariantClasses[variant].replace('{active}', (tab.id === activeTab).toString())}"
        disabled={tab.disabled}
        onclick={() => { if (!tab.disabled) onChange?.(tab.id); }}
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

{#each tabs as tab (tab.id)}
  <div
    id={`${tab.id}-panel`}
    role="tabpanel"
    aria-labelledby={`${tab.id}-trigger`}
    hidden={tab.id !== activeTab}
    class="animate-fade-in"
  >
    {#if tab.id === activeTab}
      <slot name={tab.id} />
    {/if}
  </div>
{/each}