<!-- Update Banner Component -->
<script lang="ts">
  import { updateAvailable, updateInfo, updaterStore } from '$lib/stores/updater';
  import Card from '$lib/components/ui/Card.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { notifications } from '$lib/stores/notifications';

  let updated = $state(false);

  async function handleUpdate() {
    const info = $updateInfo;
    if (!info?.downloadUrl) return;

    try {
      const path = await updaterStore.downloadUpdate(info.downloadUrl);
      await updaterStore.installUpdate(path);
      updated = true;
      notifications.success('Update Installed', 'RuaS has been updated. Restart to apply.');
    } catch (err) {
      notifications.error('Update Failed', err instanceof Error ? err.message : 'Unknown error');
    }
  }
</script>

{#if $updateAvailable && !updated}
  <div class="max-w-7xl mx-auto w-full px-4 sm:px-6 lg:px-8 pt-4 aura aura-sm aura-block">
    <Card class="border-primary/30 bg-primary/5 animate-slide-in-top" padding="md" tilt>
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
          <Button variant="primary" size="sm" leftIcon="download" onclick={handleUpdate}>Update</Button>
          <Button variant="ghost" size="sm" onclick={() => updaterStore.dismissUpdate()} aria-label="Dismiss update notification">
            <Icon name="x" class="w-4 h-4" />
          </Button>
        </div>
      </div>
    </Card>
  </div>
{/if}
