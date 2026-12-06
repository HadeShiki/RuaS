<!-- Update Banner Component -->
<script lang="ts">
  import { updateAvailable, updateInfo } from '$lib/stores/updater';
  import { updaterStore } from '$lib/stores/updater';
  import Card from '$lib/components/ui/Card.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { onMount } from 'svelte';
  
  let dismissible = true;
  let dismissed = false;

  $: if (dismissed) $updateAvailable = false;

  async function handleUpdate() {
    const info = $updateInfo;
    if (info?.downloadUrl) {
      try {
        const path = await updaterStore.downloadUpdate(info.downloadUrl);
        await updaterStore.installUpdate(path);
      } catch (err) {
        console.error('Update failed:', err);
      }
    }
  }

  function handleDismiss() {
    dismissed = true;
    updaterStore.dismissUpdate();
  }
</script>

{#if $updateAvailable && !dismissed}
<Card class="border-primary/30 bg-primary/5 animate-slide-in-top" padding="md">
  <div class="flex items-start justify-between gap-4">
    <div class="flex-1">
      <div class="flex items-center gap-2 mb-2">
        <Badge variant="primary" dot>Update Available</Badge>
        {#if $updateInfo?.latestVersion}
          <span class="text-sm font-mono text-base-content/70">v{$updateInfo.latestVersion}</span>
        {/if}
      </div>
      <p class="text-sm text-base-content/80 mb-3">
        {$updateInfo?.releaseName ?? 'A new version'} is ready to install.
      </p>
      {#if $updateInfo?.changelog}
        <details class="text-xs text-base-content/60">
          <summary class="cursor-pointer mb-1">View changelog</summary>
          <div class="whitespace-pre-wrap font-mono max-h-32 overflow-auto">{$updateInfo.changelog}</div>
        </details>
      {/if}
    </div>
    <div class="flex items-center gap-2 flex-shrink-0">
      <Button variant="primary" size="sm" leftIcon="download" onclick={handleUpdate}>
        Update Now
      </Button>
      {#if dismissible}
        <Button variant="ghost" size="sm" class="p-2" onclick={handleDismiss} aria-label="Dismiss update notification">
          <Icon name="x" class="w-4 h-4" />
        </Button>
      {/if}
    </div>
  </div>
</Card>
{/if}