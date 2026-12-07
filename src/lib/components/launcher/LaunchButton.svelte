<!-- Launch Button Component -->
<script lang="ts">
  import { launcherStore } from '$lib/stores/launcher';
  import { notifications } from '$lib/stores/notifications';
  import Button from '$lib/components/ui/Button.svelte';
  import { onMount } from 'svelte';
  import type { ButtonProps } from '$lib/types';

  let {
    placeId,
    jobId,
    gameInstanceId,
    variant = 'primary',
    size = 'lg',
    disabled = false,
    class: className,
  }: {
    placeId: number;
    jobId?: string;
    gameInstanceId?: string;
    variant?: ButtonProps['variant'];
    size?: ButtonProps['size'];
    disabled?: boolean;
    class?: string;
  } = $props();

  let isLaunching = $state(false);
  let robloxDetected = $state<boolean | null>(null);

  onMount(async () => {
    robloxDetected = !!(await launcherStore.detectRoblox());
  });

  async function handleLaunch() {
    if (isLaunching || disabled) return;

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
        if (response.pid == null) {
          notifications.success('Opening Roblox', 'Game link handed off to the Roblox client');
        } else {
          notifications.success('Game Launched', `Joining place ${placeId}...`);
        }
      } else {
        notifications.error('Launch Failed', response.error ?? 'Unknown error');
      }
    } finally {
      isLaunching = false;
    }
  }
</script>

{#if robloxDetected === false}
  <Button
    variant="ghost"
    {size}
    leftIcon="alert-triangle"
    class={className}
    onclick={() => notifications.warning('Roblox Not Found', 'Install Roblox or set its path in Settings')}
  >
    Roblox Not Installed
  </Button>
{:else}
  <Button
    {variant}
    {size}
    disabled={disabled || isLaunching || robloxDetected === null}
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
