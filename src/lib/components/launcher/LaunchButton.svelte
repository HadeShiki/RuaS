<!-- Launch Button Component -->
<script lang="ts">
  import { launcherStore } from '$lib/stores/launcher';
  import { notifications } from '$lib/stores/notifications';
  import Button from '$lib/components/ui/Button.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { onMount } from 'svelte';
  
  let { placeId, jobId, gameInstanceId, variant = 'primary', size = 'lg', disabled = false, class: className } = $props();

  let isLaunching = false;
  let robloxDetected = false;

  onMount(() => {
    launcherStore.detectRoblox().then(path => {
      robloxDetected = !!path;
    });
  });

  async function handleLaunch() {
    if (isLaunching || disabled || !robloxDetected) return;
    
    isLaunching = true;
    try {
      const response = await launcherStore.launchGame({
        placeId,
        jobId,
        gameInstanceId,
        isPlayTogether: false,
        customArgs: [],
      });
      
      if (response.success) {
        notifications.success('Game Launched', `Joining place ${placeId}...`);
      } else {
        notifications.error('Launch Failed', response.error ?? 'Unknown error');
      }
    } catch (err) {
      notifications.error('Launch Failed', err instanceof Error ? err.message : 'Unknown error');
    } finally {
      isLaunching = false;
    }
  }
</script>

{#if !robloxDetected}
  <Button
    variant="ghost"
    {size}
    disabled
    leftIcon="alert-triangle"
    class={className}
    onclick={() => notifications.warning('Roblox Not Found', 'Please install Roblox or set the path in settings')}
  >
    Roblox Not Installed
  </Button>
{:else}
  <Button
    variant={variant}
    {size}
    disabled={disabled || isLaunching}
    loading={isLaunching}
    leftIcon={isLaunching ? undefined : 'play'}
    class={className}
    onclick={handleLaunch}
  >
    {#if isLaunching}
      Launching...
    {:else if jobId}
      Join Server
    {:else}
      Play
    {/if}
  </Button>
{/if}