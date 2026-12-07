<!-- Roblox Status Component -->
<script lang="ts">
  import { launcherStore, robloxPath } from '$lib/stores/launcher';
  import Card from '$lib/components/ui/Card.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { onMount } from 'svelte';

  let detecting = $state(false);

  onMount(() => {
    if (!$robloxPath) void launcherStore.detectRoblox();
  });

  async function handleDetect() {
    detecting = true;
    await launcherStore.detectRoblox();
    detecting = false;
  }

  async function handleOpenFolder() {
    if (!$robloxPath) return;
    const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
    await revealItemInDir($robloxPath);
  }
</script>

<Card padding="md" tilt class="flex flex-col gap-3">
  <div class="flex items-center justify-between gap-4">
    <div class="flex items-center gap-3 min-w-0">
      <div class="p-3 rounded-xl flex-shrink-0 {$robloxPath ? 'bg-success/10' : 'bg-error/10'}">
        <Icon
          name={$robloxPath ? 'check-circle' : 'alert-triangle'}
          class="w-6 h-6 {$robloxPath ? 'text-success' : 'text-error'}"
        />
      </div>
      <div class="min-w-0">
        <h3 class="font-semibold text-base-content">Roblox Status</h3>
        <p class="text-sm text-base-content/70">
          {$robloxPath ? 'Roblox detected and ready to launch' : 'Roblox not found'}
        </p>
      </div>
    </div>

    <div class="flex items-center gap-2 flex-shrink-0">
      {#if $robloxPath}
        <Badge variant="success" dot>Detected</Badge>
        <Button variant="ghost" size="sm" leftIcon="folder" onclick={handleOpenFolder}>Open</Button>
      {:else}
        <Badge variant="error" dot>Not Found</Badge>
        <Button
          variant="primary"
          size="sm"
          leftIcon="search"
          loading={detecting}
          onclick={handleDetect}
        >
          Detect
        </Button>
      {/if}
    </div>
  </div>

  {#if $robloxPath}
    <p class="text-xs text-base-content/50 font-mono truncate border-t border-base-300 pt-3">
      {$robloxPath}
    </p>
  {/if}
</Card>
