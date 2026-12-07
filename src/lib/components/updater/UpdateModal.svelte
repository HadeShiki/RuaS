<!-- Update Modal Component -->
<script lang="ts">
  import { updateInfo, downloadProgress, updaterStore } from '$lib/stores/updater';
  import Modal from '$lib/components/ui/Modal.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Progress from '$lib/components/ui/Progress.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { notifications } from '$lib/stores/notifications';

  let {
    isOpen = false,
    onClose,
  }: { isOpen?: boolean; onClose?: () => void } = $props();

  let stage = $state<'changelog' | 'downloading' | 'installing' | 'complete'>('changelog');

  async function startUpdate() {
    const info = $updateInfo;
    if (!info?.downloadUrl) return;

    stage = 'downloading';
    try {
      const path = await updaterStore.downloadUpdate(info.downloadUrl);
      stage = 'installing';
      await updaterStore.installUpdate(path);
      stage = 'complete';
      setTimeout(() => {
        onClose?.();
        stage = 'changelog';
      }, 2000);
    } catch (err) {
      notifications.error('Update Failed', err instanceof Error ? err.message : 'Unknown error');
      stage = 'changelog';
    }
  }

  function cancel() {
    onClose?.();
    stage = 'changelog';
  }
</script>

<Modal
  {isOpen}
  {onClose}
  title="Update Available"
  description="A new version of RuaS is ready to install"
  size="md"
  closeOnOverlayClick={stage === 'changelog'}
  closeOnEscape={stage === 'changelog'}
>
  {#if stage === 'changelog'}
    <div class="space-y-4 max-h-80 overflow-auto">
      {#if $updateInfo?.changelog}
        <pre class="text-sm whitespace-pre-wrap font-sans text-base-content/80">{$updateInfo.changelog}</pre>
      {:else}
        <p class="text-base-content/70">No changelog available.</p>
      {/if}
    </div>
    <div class="flex justify-end gap-2 mt-6">
      <Button variant="ghost" onclick={cancel}>Later</Button>
      <Button variant="primary" leftIcon="download" onclick={startUpdate}>Download & Install</Button>
    </div>

  {:else if stage === 'downloading'}
    <div class="space-y-4 text-center">
      <div class="flex items-center justify-center gap-3">
        <Icon name="loader" class="w-6 h-6 text-primary animate-spin" />
        <span class="font-medium text-base-content">Downloading update...</span>
      </div>
      <Progress
        value={($downloadProgress?.progress ?? 0) * 100}
        max={100}
        showLabel
        label="Download progress"
        size="lg"
      />
    </div>

  {:else if stage === 'installing'}
    <div class="space-y-4 text-center">
      <div class="flex items-center justify-center gap-3">
        <Icon name="cpu" class="w-6 h-6 text-primary animate-pulse" />
        <span class="font-medium text-base-content">Installing update...</span>
      </div>
      <Progress indeterminate size="lg" label="Installing" />
    </div>

  {:else}
    <div class="space-y-4 text-center">
      <Icon name="check-circle" class="w-12 h-12 text-success mx-auto" />
      <p class="text-xl font-semibold text-base-content">Update Complete</p>
      <p class="text-base-content/70">RuaS will restart to apply the update.</p>
    </div>
  {/if}
</Modal>
