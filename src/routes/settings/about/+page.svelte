<!-- About Settings Page -->
<script lang="ts">
  import { getAppInfo, openExternal } from '$lib/api';
  import { onMount } from 'svelte';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { notifications } from '$lib/stores/notifications';
  import { updateInfo, updaterStore } from '$lib/stores/updater';
  import { APP_NAME, APP_VERSION, AUTHOR, GITHUB_REPO } from '$lib/utils';
  import type { AppInfo } from '$lib/types';

  let appInfo = $state<AppInfo>({
    name: APP_NAME,
    version: APP_VERSION,
    author: AUTHOR,
    githubRepo: GITHUB_REPO,
    protocolScheme: 'roblox-player',
  });

  let systemInfo = $state({
    platform: '',
    userAgent: '',
    language: '',
    screen: '',
  });

  onMount(async () => {
    systemInfo = {
      platform: navigator.platform,
      userAgent: navigator.userAgent,
      language: navigator.language,
      screen: `${screen.width}×${screen.height} @ ${screen.colorDepth}-bit`,
    };

    try {
      appInfo = await getAppInfo();
    } catch {
      // Running outside the desktop shell; keep defaults.
    }
  });

  async function handleCheckUpdates() {
    const info = await updaterStore.checkUpdates();
    if (info.available) {
      notifications.info('Update Available', `Version ${info.latestVersion} is ready`);
    } else {
      notifications.success('Up to Date', 'You are running the latest version');
    }
  }
</script>

<div class="space-y-8 animate-fade-in">
  <SettingsSection title="About RuaS" icon="info" description="Version and build information">
    <Card padding="lg" class="text-center">
      <div class="p-4 rounded-2xl bg-primary/10 text-primary inline-flex mb-6">
        <Icon name="gamepad-2" class="w-10 h-10" />
      </div>
      <h2 class="text-3xl font-bold text-base-content mb-1">{appInfo.name}</h2>
      <p class="text-base-content/70 mb-2">Version {appInfo.version}</p>
      <p class="text-sm text-base-content/50">by {appInfo.author}</p>

      <div class="flex flex-wrap items-center justify-center gap-2 mt-6">
        <Badge variant="primary">{appInfo.protocolScheme}</Badge>
        <Badge variant="neutral">Tauri v2</Badge>
        <Badge variant="neutral">SvelteKit 5</Badge>
        <Badge variant="neutral">Rust</Badge>
      </div>
    </Card>
  </SettingsSection>

  <SettingsSection title="Links" icon="external-link" description="Useful links and resources">
    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      <Button
        variant="outline"
        class="justify-start gap-3 h-auto py-3"
        leftIcon="github"
        onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}`)}
      >
        <span class="text-left">
          <span class="block font-medium">GitHub Repository</span>
          <span class="block text-sm opacity-60">Source code and releases</span>
        </span>
      </Button>

      <Button
        variant="outline"
        class="justify-start gap-3 h-auto py-3"
        leftIcon="alert-circle"
        onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}/issues`)}
      >
        <span class="text-left">
          <span class="block font-medium">Report Issues</span>
          <span class="block text-sm opacity-60">Bug reports and requests</span>
        </span>
      </Button>

      <Button
        variant="outline"
        class="justify-start gap-3 h-auto py-3"
        leftIcon="book-open"
        onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}#readme`)}
      >
        <span class="text-left">
          <span class="block font-medium">Documentation</span>
          <span class="block text-sm opacity-60">Guides and tutorials</span>
        </span>
      </Button>

      <Button
        variant="outline"
        class="justify-start gap-3 h-auto py-3"
        leftIcon="message-square"
        onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}/discussions`)}
      >
        <span class="text-left">
          <span class="block font-medium">Discussions</span>
          <span class="block text-sm opacity-60">Community and support</span>
        </span>
      </Button>
    </div>
  </SettingsSection>

  <SettingsSection title="System Information" icon="cpu" description="Debug information for troubleshooting">
    <Card padding="md">
      <dl class="space-y-2 font-mono text-sm">
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">Platform</dt>
          <dd class="text-base-content truncate">{systemInfo.platform || 'Unknown'}</dd>
        </div>
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">Language</dt>
          <dd class="text-base-content">{systemInfo.language || 'Unknown'}</dd>
        </div>
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">Display</dt>
          <dd class="text-base-content">{systemInfo.screen || 'Unknown'}</dd>
        </div>
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">User agent</dt>
          <dd class="text-base-content truncate max-w-[14rem]">{systemInfo.userAgent || 'Unknown'}</dd>
        </div>
      </dl>
    </Card>
  </SettingsSection>

  <SettingsSection title="Legal" icon="file-text" description="Licences and legal information">
    <Card padding="md">
      <h3 class="font-medium text-base-content mb-3">Third-party licences</h3>
      <dl class="space-y-2 text-sm">
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">Tauri</dt>
          <dd class="text-base-content">MIT / Apache-2.0</dd>
        </div>
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">SvelteKit</dt>
          <dd class="text-base-content">MIT</dd>
        </div>
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">Rust</dt>
          <dd class="text-base-content">MIT / Apache-2.0</dd>
        </div>
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">daisyUI</dt>
          <dd class="text-base-content">MIT</dd>
        </div>
        <div class="flex justify-between gap-4">
          <dt class="text-base-content/70">Tailwind CSS</dt>
          <dd class="text-base-content">MIT</dd>
        </div>
      </dl>
      <p class="text-sm text-base-content/70 mt-4">
        RuaS is licensed under the MIT License. See the
        <a
          href={`https://github.com/${appInfo.githubRepo}/blob/main/LICENSE`}
          target="_blank"
          rel="noreferrer"
          class="underline hover:text-primary"
        >
          LICENSE file
        </a>
        for details.
      </p>
    </Card>
  </SettingsSection>

  <SettingsSection title="Updates" icon="refresh-cw" description="Check for application updates">
    <div class="flex flex-wrap items-center gap-3">
      <Button variant="primary" leftIcon="refresh-cw" onclick={handleCheckUpdates}>
        Check for Updates
      </Button>
      <Button
        variant="outline"
        leftIcon="download"
        onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}/releases`)}
      >
        View Releases
      </Button>
      {#if $updateInfo?.latestVersion}
        <span class="text-sm text-base-content/60 font-mono">Latest: v{$updateInfo.latestVersion}</span>
      {/if}
    </div>
  </SettingsSection>
</div>
