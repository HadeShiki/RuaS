<!-- Home / Dashboard Page -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { themeStore } from '$lib/stores/theme';
  import { launcherStore, isLaunching, activeProcesses, robloxPath } from '$lib/stores/launcher';
  import { updaterStore, updateAvailable, isChecking } from '$lib/stores/updater';
  import { notifications } from '$lib/stores/notifications';
  import { launcherSettings } from '$lib/stores/settings';
  import Card from '$lib/components/ui/Card.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import Progress from '$lib/components/ui/Progress.svelte';
  import Tabs from '$lib/components/ui/Tabs.svelte';
  import GameCard from '$lib/components/launcher/GameCard.svelte';
  import RobloxStatus from '$lib/components/launcher/RobloxStatus.svelte';
  import LaunchButton from '$lib/components/launcher/LaunchButton.svelte';
  import UpdateBanner from '$lib/components/updater/UpdateBanner.svelte';
  import UpdateModal from '$lib/components/updater/UpdateModal.svelte';
  import { goto } from '$app/navigation';
  
  let quickLaunchPlaceId = '';
  let showUpdateModal = false;
  let activeTab = 'dashboard';
  
  const tabs = [
    { id: 'dashboard', label: 'Dashboard', icon: 'home' },
    { id: 'launch', label: 'Quick Launch', icon: 'play' },
    { id: 'processes', label: 'Active Games', icon: 'activity' },
  ];

  async function handleQuickLaunch() {
    const placeId = parseInt(quickLaunchPlaceId, 10);
    if (!placeId || isNaN(placeId)) {
      notifications.error('Invalid Place ID', 'Please enter a valid Roblox Place ID');
      return;
    }
    
    await launcherStore.launchGame({
      placeId,
      jobId: undefined,
      gameInstanceId: undefined,
      isPlayTogether: false,
      customArgs: [],
    });
    quickLaunchPlaceId = '';
  }

  async function handleKillProcess(pid: number) {
    await launcherStore.killProcess(pid);
  }

  async function checkUpdates() {
    await updaterStore.checkUpdates();
  }

  onMount(async () => {
    await launcherStore.detectRoblox();
    await updaterStore.checkUpdates();
  });
</script>

<div class="min-h-screen flex flex-col">
  <!-- Update Banner -->
  <UpdateBanner />

  <!-- Header -->
  <header class="sticky top-0 z-[100] bg-base-100/80 backdrop-blur-lg border-b border-base-300">
    <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
      <div class="flex items-center justify-between h-16">
        <div class="flex items-center gap-4">
          <a href="/" class="flex items-center gap-2" data-sveltekit-preload-data="hover">
            <div class="p-2 rounded-xl bg-primary/10 text-primary">
              <Icon name="gamepad-2" class="w-6 h-6" />
            </div>
            <span class="font-bold text-xl text-base-content">RuaS</span>
          </a>
          
          <Tabs {tabs} {activeTab} onChange={activeTab} variant="soft" class="hidden md:flex" />
        </div>

        <div class="flex items-center gap-3">
          <Button variant="ghost" size="sm" leftIcon={$themeStore === 'dark' ? 'sun' : 'moon'} onclick={() => $themeStore.toggle()}>
            Theme
          </Button>
          
          <Button variant="primary" size="sm" leftIcon="refresh-cw" loading={$isChecking} onclick={checkUpdates}>
            Check Updates
          </Button>
          
          <Button variant="ghost" size="sm" leftIcon="settings" onclick={() => goto('/settings')}>
            Settings
          </Button>
        </div>
      </div>
    </div>
  </header>

  <!-- Main Content -->
  <main class="flex-1 max-w-7xl mx-auto w-full px-4 sm:px-6 lg:px-8 py-6">
    {#if activeTab === 'dashboard'}
      <!-- Dashboard -->
      <div class="space-y-6 animate-fade-in">
        <!-- Welcome Section -->
        <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
          <div>
            <h1 class="text-3xl font-bold text-base-content">Welcome back</h1>
            <p class="text-base-content/70 mt-1">Launch your favorite Roblox games instantly</p>
          </div>
          <div class="flex items-center gap-3">
            <LaunchButton placeId={1818} size="lg" />
          </div>
        </div>

        <!-- Status Cards -->
        <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
          <RobloxStatus />
          
          <Card padding="md">
            <div class="flex items-center justify-between">
              <div>
                <p class="text-sm text-base-content/70">Update Channel</p>
                <p class="font-semibold text-base-content capitalize">{$updaterStore.config?.channel ?? 'stable'}</p>
              </div>
              <div class="p-2 rounded-xl bg-primary/10 text-primary">
                <Icon name="git-branch" class="w-5 h-5" />
              </div>
            </div>
          </Card>

          <Card padding="md">
            <div class="flex items-center justify-between">
              <div>
                <p class="text-sm text-base-content/70">Version</p>
                <p class="font-semibold text-base-content font-mono">{$updateInfo?.currentVersion ?? '0.1.0'}</p>
              </div>
              {#if $updateAvailable}
                <Badge variant="success" dot>Update Ready</Badge>
              {:else}
                <Badge variant="neutral">Up to Date</Badge>
              {/if}
            </div>
          </Card>
        </div>

        <!-- Quick Launch -->
        <Card padding="lg">
          <h2 class="text-lg font-semibold text-base-content mb-4">Quick Launch</h2>
          <div class="flex flex-col sm:flex-row gap-3">
            <Input
              type="number"
              placeholder="Enter Place ID (e.g., 1818)"
              value={quickLaunchPlaceId}
              onChange={v => quickLaunchPlaceId = v}
              class="flex-1"
              leftIcon="search"
            />
            <Button variant="primary" size="lg" leftIcon="play" onclick={handleQuickLaunch} disabled={!quickLaunchPlaceId || $isLaunching}>
              Launch Game
            </Button>
          </div>
          <p class="text-xs text-base-content/50 mt-2">Find Place IDs in the game URL: roblox.com/games/<b>PLACE_ID</b>/game-name</p>
        </Card>

        <!-- Popular Games (Placeholder) -->
        <div>
          <div class="flex items-center justify-between mb-4">
            <h2 class="text-lg font-semibold text-base-content">Popular Games</h2>
            <Button variant="ghost" size="sm">View All</Button>
          </div>
          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            {#each [
              { placeId: 1818, name: 'Work at a Pizza Place', playing: 12500, visits: 4.2e9, genre: 'Town & City' },
              { placeId: 2753915549, name: 'Blox Fruits', playing: 85000, visits: 28e9, genre: 'Adventure' },
              { placeId: 6872274481, name: 'Pet Simulator X', playing: 45000, visits: 12e9, genre: 'Simulation' },
              { placeId: 3233893879, name: 'Tower of Hell', playing: 28000, visits: 18e9, genre: 'Obby' },
              { placeId: 258258996, name: 'Arsenal', playing: 15000, visits: 8.5e9, genre: 'FPS' },
              { placeId: 4716045691, name: 'Doors', playing: 22000, visits: 6.2e9, genre: 'Horror' },
            ]} (game)
              <GameCard({ game }) />
            {/each}
          </div>
        </div>
      </div>

    {:else if activeTab === 'launch'}
      <!-- Quick Launch Full Page -->
      <div class="animate-fade-in">
        <h1 class="text-3xl font-bold text-base-content mb-6">Quick Launch</h1>
        
        <Card padding="lg" class="max-w-2xl">
          <h2 class="text-lg font-semibold text-base-content mb-4">Launch by Place ID</h2>
          
          <div class="space-y-4">
            <div>
              <label class="font-medium text-base-content block mb-1">Place ID</label>
              <Input
                type="number"
                placeholder="1818"
                value={quickLaunchPlaceId}
                onChange={v => quickLaunchPlaceId = v}
                leftIcon="hash"
              />
            </div>
            
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label class="font-medium text-base-content block mb-1">Job ID (Optional)</label>
                <Input
                  type="text"
                  placeholder="Server Job ID"
                  leftIcon="server"
                />
              </div>
              <div>
                <label class="font-medium text-base-content block mb-1">Game Instance ID (Optional)</label>
                <Input
                  type="text"
                  placeholder="Game Instance ID"
                  leftIcon="database"
                />
              </div>
            </div>
            
            <div class="flex gap-3 pt-4">
              <LaunchButton 
                placeId={parseInt(quickLaunchPlaceId) || 0} 
                size="lg" 
                class="flex-1"
                disabled={!quickLaunchPlaceId}
              />
              <Button variant="secondary" size="lg" leftIcon="refresh-cw" onclick={() => quickLaunchPlaceId = ''}>
                Clear
              </Button>
            </div>
          </div>
        </Card>

        <!-- Recent Places -->
        <div class="mt-8">
          <h2 class="text-lg font-semibold text-base-content mb-4">Recent Places</h2>
          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            {#each [
              { placeId: 1818, name: 'Work at a Pizza Place', lastPlayed: '2 hours ago' },
              { placeId: 2753915549, name: 'Blox Fruits', lastPlayed: 'Yesterday' },
              { placeId: 6872274481, name: 'Pet Simulator X', lastPlayed: '3 days ago' },
            ] as const} (game)
              <Card variant="interactive" padding="md" onclick={() => quickLaunchPlaceId = String(game.placeId)}>
                <div class="flex items-center gap-3">
                  <div class="p-2 rounded-lg bg-primary/10 text-primary">
                    <Icon name="gamepad-2" class="w-5 h-5" />
                  </div>
                  <div class="flex-1 min-w-0">
                    <p class="font-medium text-base-content truncate">{game.name}</p>
                    <p class="text-sm text-base-content/50">Played {game.lastPlayed}</p>
                  </div>
                  <Icon name="chevron-right" class="w-5 h-5 text-base-content/30" />
                </div>
              </Card>
            {/each}
          </div>
        </div>
      </div>

    {:else if activeTab === 'processes'}
      <!-- Active Processes -->
      <div class="animate-fade-in">
        <div class="flex items-center justify-between mb-6">
          <h1 class="text-3xl font-bold text-base-content">Active Games</h1>
          <Button variant="secondary" size="sm" leftIcon="x" onclick={() => launcherStore.killAllProcesses()} disabled={$activeProcesses.length === 0}>
            Kill All ({$activeProcesses.length})
          </Button>
        </div>

        {#if $activeProcesses.length > 0}
          <div class="space-y-3" role="list">
            {#each $activeProcesses as process (process.pid)}
              <Card padding="md" variant="interactive" class="flex items-center justify-between gap-4">
                <div class="flex items-center gap-4">
                  <div class="p-2 rounded-xl bg-primary/10 text-primary">
                    <Icon name="gamepad-2" class="w-5 h-5" />
                  </div>
                  <div>
                    <p class="font-medium text-base-content">
                      Place ID: <span class="font-mono">{process.placeId ?? 'Unknown'}</span>
                    </p>
                    <p class="text-sm text-base-content/70">
                      PID: <span class="font-mono">{process.pid}</span> • Started {process.startedAt}
                    </p>
                  </div>
                </div>
                <div class="flex items-center gap-2">
                  <Badge variant="success" dot>Running</Badge>
                  <Button variant="ghost" size="sm" leftIcon="x" onclick={() => handleKillProcess(process.pid)} aria-label="Kill process">
                    End
                  </Button>
                </div>
              </Card>
            {/each}
          </div>
        {:else}
          <Card padding="xl" class="text-center">
            <Icon name="gamepad-2" class="w-16 h-16 text-base-content/20 mx-auto mb-4" />
            <h2 class="text-xl font-semibold text-base-content mb-2">No Active Games</h2>
            <p class="text-base-content/70 mb-6">Launch a game to see it here</p>
            <LaunchButton placeId={1818} size="lg" />
          </Card>
        {/if}
      </div>
    {/if}
  </main>

  <!-- Update Modal -->
  <UpdateModal {showUpdateModal} onClose={() => showUpdateModal = false} />
</div>

<script lang="ts" context="module">
  // Import GameCard component for the popular games section
  import GameCard from '$lib/components/launcher/GameCard.svelte';
  
  // Make it available in the template
  export { GameCard };
</script>