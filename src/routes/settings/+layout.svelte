<!-- Settings Layout -->
<script lang="ts">
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import Sidebar from '$lib/components/ui/Sidebar.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import type { SidebarSection } from '$lib/types';

  let { children } = $props();

  const sections: SidebarSection[] = [
    { id: 'general', label: 'General', icon: 'home' },
    { id: 'appearance', label: 'Appearance', icon: 'palette' },
    { id: 'tweaks', label: 'Tweaks', icon: 'zap' },
    { id: 'advanced', label: 'Advanced', icon: 'settings' },
    { id: 'diagnostics', label: 'Diagnostics', icon: 'activity' },
    { id: 'about', label: 'About', icon: 'info' },
  ];

  let sidebarOpen = $state(false);

  const activeSection = $derived(page.url.pathname.split('/').filter(Boolean).pop() ?? 'general');

  function handleSectionChange(sectionId: string) {
    sidebarOpen = false;
    void goto(`/settings/${sectionId}`);
  }
</script>

<div class="min-h-screen flex w-full">
  <Sidebar
    isOpen={sidebarOpen}
    onClose={() => (sidebarOpen = false)}
    {sections}
    {activeSection}
    onSectionChange={handleSectionChange}
  />

  <main class="flex-1 min-w-0">
    <header class="sticky top-0 z-[100] bg-base-100/80 backdrop-blur-lg border-b border-base-300">
      <div class="flex items-center justify-between gap-2 h-16 px-4 sm:px-6 lg:px-8">
        <div class="flex items-center gap-2">
          <button
            type="button"
            class="btn btn-ghost btn-sm btn-square lg:hidden"
            onclick={() => (sidebarOpen = true)}
            aria-label="Open settings navigation"
          >
            <Icon name="menu" class="w-5 h-5" />
          </button>
          <a href="/" class="flex items-center gap-2 px-2 py-1 rounded-lg hover:bg-base-200 transition-colors">
            <Icon name="arrow-left" class="w-4 h-4 text-base-content/60" />
            <span class="text-sm font-medium text-base-content/80">Back to launcher</span>
          </a>
        </div>
        <span class="text-sm text-base-content/60">Settings</span>
      </div>
    </header>

    <div class="max-w-3xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <header class="mb-8">
        <h1 class="text-3xl font-bold text-base-content">Settings</h1>
        <p class="text-base-content/70 mt-1">Customize your RuaS experience</p>
      </header>

      {@render children?.()}
    </div>
  </main>
</div>
