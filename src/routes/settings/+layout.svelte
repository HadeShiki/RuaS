<!-- Settings Layout -->
<script lang="ts">
  import { page } from '$app/state';
  import Sidebar from '$lib/components/ui/Sidebar.svelte';
  import { themeStore } from '$lib/stores/theme';
  
  const sections = [
    { id: 'general', label: 'General', icon: 'home' },
    { id: 'appearance', label: 'Appearance', icon: 'palette' },
    { id: 'advanced', label: 'Advanced', icon: 'settings' },
    { id: 'about', label: 'About', icon: 'info' },
  ];

  let sidebarOpen = false;
  let activeSection = page.url.pathname.split('/').pop() ?? 'general';

  function handleSectionChange(sectionId: string) {
    activeSection = sectionId;
  }
</script>

<div class="min-h-screen flex">
  <!-- Sidebar -->
  <Sidebar
    {isOpen: sidebarOpen}
    onClose={() => sidebarOpen = false}
    {sections}
    activeSection={activeSection}
    onSectionChange={handleSectionChange}
  />

  <!-- Main Content -->
  <main class="flex-1 min-w-0 lg:pl-0">
    <header class="sticky top-0 z-[100] bg-base-100/80 backdrop-blur-lg border-b border-base-300 lg:hidden">
      <div class="flex items-center justify-between h-16 px-4">
        <button class="btn btn-ghost btn-sm" onclick={() => sidebarOpen = true}>
          <Icon name="menu" class="w-5 h-5" />
        </button>
        <h1 class="font-bold text-xl text-base-content">Settings</h1>
        <div class="w-10" />
      </div>
    </header>

    <div class="max-w-3xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <header class="mb-8">
        <h1 class="text-3xl font-bold text-base-content">Settings</h1>
        <p class="text-base-content/70 mt-1">Customize your RuaS experience</p>
      </header>

      <slot />
    </div>
  </main>
</div>

<script>
  import Icon from '$lib/components/ui/Icon.svelte';
</script>