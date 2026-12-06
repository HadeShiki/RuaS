<!-- About Settings Page -->
<script lang="ts">
  import { getAppInfo } from '$lib/api';
  import { onMount } from 'svelte';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { notifications } from '$lib/stores/notifications';
  import { openExternal } from '$lib/api';
  
  let appInfo = {
    name: 'RuaS',
    version: '0.1.0',
    author: 'Lunar',
    githubRepo: 'lunar/ruas',
    protocolScheme: 'roblox-player',
  };

  onMount(async () => {
    try {
      appInfo = await getAppInfo();
    } catch {
      // Use defaults
    }
  });

  async function handleOpenGitHub() {
    await openExternal(`https://github.com/${appInfo.githubRepo}`);
  }

  async function handleOpenIssues() {
    await openExternal(`https://github.com/${appInfo.githubRepo}/issues`);
  }

  async function handleCheckUpdates() {
    notifications.info('Checking for updates...', 'Please wait');
    // This would trigger the updater store check
  }
</script>

<div class="space-y-8 animate-fade-in">
  <!-- App Info -->
  <SettingsSection title="About RuaS" icon="info" description="Version and build information">
    <Card padding="lg" class="text-center">
      <div class="p-4 rounded-2xl bg-primary/10 text-primary inline-flex mb-6">
        <Icon name="gamepad-2" class="w-10 h-10" />
      </div>
      <h1 class="text-3xl font-bold text-base-content mb-1">{appInfo.name}</h1>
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

  <!-- Links -->
  <SettingsSection title="Links" icon="external-link" description="Useful links and resources">
    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      <Button variant="outline" class="w-full justify-start gap-3" leftIcon="github" onclick={handleOpenGitHub}>
        <div class="text-left">
          <p class="font-medium">GitHub Repository</p>
          <p class="text-sm text-base-content/50">Source code & releases</p>
        </div>
      </Button>
      
      <Button variant="outline" class="w-full justify-start gap-3" leftIcon="alert-circle" onclick={handleOpenIssues}>
        <div class="text-left">
          <p class="font-medium">Report Issues</p>
          <p class="text-sm text-base-content/50">Bug reports & feature requests</p>
        </div>
      </Button>

      <Button variant="outline" class="w-full justify-start gap-3" leftIcon="book-open" onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}/wiki`)}>
        <div class="text-left">
          <p class="font-medium">Documentation</p>
          <p class="text-sm text-base-content/50">Guides & tutorials</p>
        </div>
      </Button>

      <Button variant="outline" class="w-full justify-start gap-3" leftIcon="message-square" onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}/discussions`)}>
        <div class="text-left">
          <p class="font-medium">Discussions</p>
          <p class="text-sm text-base-content/50">Community & support</p>
        </div>
      </Button>
    </div>
  </SettingsSection>

  <!-- System Info -->
  <SettingsSection title="System Information" icon="cpu" description="Debug information for troubleshooting">
    <Card padding="md">
      <div class="space-y-2 font-mono text-sm">
        <div class="flex justify-between">
          <span class="text-base-content/70">OS</span>
          <span class="text-base-content">{navigator.platform}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-base-content/70">User Agent</span>
          <span class="text-base-content truncate max-w-[200px]">{navigator.userAgent}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-base-content/70">Language</span>
          <span class="text-base-content">{navigator.language}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-base-content/70">Cookie Enabled</span>
          <span class="text-base-content">{navigator.cookieEnabled ? 'Yes' : 'No'}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-base-content/70">On Line</span>
          <span class="text-base-content">{navigator.onLine ? 'Yes' : 'No'}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-base-content/70">Screen Resolution</span>
          <span class="text-base-content">{screen.width}×{screen.height}</span>
        </div>
        <div class="flex justify-between">
          <span class="text-base-content/70">Color Depth</span>
          <span class="text-base-content">{screen.colorDepth} bit</span>
        </div>
      </div>
    </Card>
  </SettingsSection>

  <!-- Legal -->
  <SettingsSection title="Legal" icon="file-text" description="Licenses and legal information">
    <div class="space-y-4">
      <Card padding="md">
        <h3 class="font-medium text-base-content mb-3">Third-Party Licenses</h3>
        <p class="text-sm text-base-content/70 mb-4">
          RuaS is built with open-source software. We're grateful to the communities behind these projects.
        </p>
        <div class="space-y-2 text-sm">
          <div class="flex justify-between">
            <span class="text-base-content/70">Tauri</span>
            <span class="text-base-content">MIT / Apache-2.0</span>
          </div>
          <div class="flex justify-between">
            <span class="text-base-content/70">SvelteKit</span>
            <span class="text-base-content">MIT</span>
          </div>
          <div class="flex justify-between">
            <span class="text-base-content/70">Rust</span>
            <span class="text-base-content">MIT / Apache-2.0</span>
          </div>
          <div class="flex justify-between">
            <span class="text-base-content/70">DaisyUI</span>
            <span class="text-base-content">MIT</span>
          </div>
          <div class="flex justify-between">
            <span class="text-base-content/70">Tailwind CSS</span>
            <span class="text-base-content">MIT</span>
          </div>
        </div>
      </Card>

      <Card padding="md">
        <h3 class="font-medium text-base-content mb-3">RuaS License</h3>
        <p class="text-sm text-base-content/70">
          RuaS is licensed under the MIT License. See the 
          <a href={`https://github.com/${appInfo.githubRepo}/blob/main/LICENSE`} target="_blank" class="underline hover:text-primary">
            LICENSE file
          </a> for details.
        </p>
      </Card>
    </div>
  </SettingsSection>

  <!-- Check for Updates -->
  <SettingsSection title="Updates" icon="refresh-cw" description="Check for application updates">
    <div class="flex items-center gap-4">
      <Button variant="primary" leftIcon="refresh-cw" onclick={handleCheckUpdates}>
        Check for Updates
      </Button>
      <Button variant="outline" leftIcon="download" onclick={() => openExternal(`https://github.com/${appInfo.githubRepo}/releases`)}>
        View Releases
      </Button>
    </div>
  </SettingsSection>
</div>