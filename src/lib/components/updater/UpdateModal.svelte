<!-- Update Modal Component -->
<script lang="ts">
  import { updateInfo, isDownloading, isInstalling, downloadProgress } from '$lib/stores/updater';
  import { updaterStore } from '$lib/stores/updater';
  import Modal from '$lib/components/ui/Modal.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Progress from '$lib/components/ui/Progress.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { onMount } from 'svelte';
  
  let { isOpen = false, onClose } = $props();

  let stage: 'changelog' | 'downloading' | 'installing' | 'complete' = 'changelog';

  async function handleStartUpdate() {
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
      console.error('Update failed:', err);
      stage = 'changelog';
    }
  }

  function handleCancel() {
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
        <div class="prose prose-sm max-w-none text-base-content/80">
          {@html $updateInfo.changelog.replace(/\n/g, '<br>')}
        </div>
      {:else}
        <p class="text-base-content/70">No changelog available.</p>
      {/if}
    </div>
    <div class="flex justify-end gap-2 mt-6">
      <Button variant="ghost" onclick={handleCancel}>Later</Button>
      <Button variant="primary" leftIcon="download" onclick={handleStartUpdate}>
        Download & Install
      </Button>
    </div>

  {:else if stage === 'downloading'}
    <div class="space-y-4 text-center">
      <div class="flex items-center justify-center gap-3">
        <Icon name="loader" class="w-8 h-8 text-primary animate-spin" />
        <span class="font-medium text-base-content">Downloading Update...</span>
      </div>
      <Progress
        value={$downloadProgress?.progress ?? 0}
        max={1}
        showLabel
        label={`${Math.round(($downloadProgress?.progress ?? 0) * 100)}%`}
        size="lg"
      />
      <p class="text-sm text-base-content/70 font-mono">
        {$downloadProgress?.downloaded ? `${($downloadProgress.downloaded / 1024 / 1024).toFixed(1)} MB / ${($downloadProgress.total / 1024 / 1024).toFixed(1)} MB` : 'Preparing...'}
      </p>
    </div>

  {:else if stage === 'installing'}
    <div class="space-y-4 text-center">
      <div class="flex items-center justify-center gap-3">
        <Icon name="cpu" class="w-8 h-8 text-primary animate-pulse" />
        <span class="font-medium text-base-content">Installing Update...</span>
      </div>
      <Progress indeterminate size="lg" />
      <p class="text-sm text-base-content/70">Please wait while the update is installed</p>
    </div>

  {:else if stage === 'complete'}
    <div class="space-y-4 text-center">
      <div class="flex items-center justify-center gap-3">
        <Icon name="check-circle" class="w-12 h-12 text-success" />
        <span class="text-xl font-semibold text-base-content">Update Complete!</span>
      </div>
      <p class="text-base-content/70">RuaS has been updated successfully. The app will restart to apply changes.</p>
    </div>
  {/if}
</Modal>