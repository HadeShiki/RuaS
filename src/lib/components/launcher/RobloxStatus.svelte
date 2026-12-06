<!-- Roblox Status Component -->
<script lang="ts">
  import { launcherStore, robloxPath } from '$lib/stores/launcher';
  import Card from '$lib/components/ui/Card.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { onMount } from 'svelte';
  
  let path: string | null = null;
  let detecting = true;

  onMount(() => {
    robloxPath.subscribe(p => { path = p; })();
    detecting = !path;
  });

  async function handleDetect() {
    detecting = true;
    await launcherStore.detectRoblox();
    detecting = false;
  }

  async function handleOpenFolder() {
    if (path) {
      await launcherStore.getRobloxPath();
    }
  }
</script>

<Card padding="md" class="flex items-center justify-between gap-4">
  <div class="flex items-center gap-3">
    <div class="p-3 rounded-xl {path ? 'bg-success/10' : 'bg-error/10'}">
      <Icon 
        name={path ? 'check-circle' : 'alert-triangle'} 
        class="w-6 h-6 {path ? 'text-success' : 'text-error'}" 
      />
    </div>
    <div>
      <h3 class="font-semibold text-base-content">Roblox Status</h3>
      <p class="text-sm text-base-content/70">
        {path ? 'Roblox detected and ready to launch' : 'Roblox not found'}
      </p>
    </div>
  </div>

  <div class="flex items-center gap-2">
    {#if path}
      <Badge variant="success" dot>Detected</Badge>
      <Button variant="ghost" size="sm" leftIcon="folder" onclick={handleOpenFolder}>
        Open Folder
      </Button>
    {:else}
      <Badge variant="error" dot>Not Found</Badge>
      <Button variant="primary" size="sm" leftIcon={detecting ? 'loader' : 'search'} loading={detecting} onclick={handleDetect}>
        {detecting ? 'Detecting...' : 'Detect Roblox'}
      </Button>
    {/if}
  </div>

  {#if path}
    <div class="w-full mt-3 pt-3 border-t border-base-300">
      <p class="text-xs text-base-content/50 font-mono truncate">{path}</p>
    </div>
  {/if}
</Card>