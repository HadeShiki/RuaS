<!-- Game Launch Page -->
<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { launcherStore } from '$lib/stores/launcher';
  import { notifications } from '$lib/stores/notifications';
  import { goto } from '$app/navigation';
  import Card from '$lib/components/ui/Card.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Progress from '$lib/components/ui/Progress.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import LaunchButton from '$lib/components/launcher/LaunchButton.svelte';
  import ServerList from '$lib/components/launcher/ServerList.svelte';
  
  const placeId = parseInt(page.params.placeId, 10);
  let gameInfo = null;
  let servers = [];
  let loadingServers = true;
  let launching = false;

  onMount(async () => {
    // In a real implementation, fetch game info from Roblox API
    gameInfo = {
      placeId,
      name: 'Loading...',
      creatorName: 'Unknown',
      playing: 0,
      visits: 0,
      favorites: 0,
      genre: 'Unknown',
    };
    
    // Simulate loading
    await new Promise(r => setTimeout(r, 500));
    
    gameInfo = {
      placeId,
      name: `Game ${placeId}`,
      creatorName: 'Developer',
      playing: Math.floor(Math.random() * 50000),
      visits: Math.floor(Math.random() * 1e9),
      favorites: Math.floor(Math.random() * 1e6),
      genre: ['Adventure', 'Obby', 'FPS', 'RPG', 'Simulation'][Math.floor(Math.random() * 5)],
    };
    
    // Load servers
    await loadServers();
  });

  async function loadServers() {
    loadingServers = true;
    // In a real implementation, fetch from Roblox API
    await new Promise(r => setTimeout(r, 1000));
    servers = Array.from({ length: 5 }, (_, i) => ({
      jobId: crypto.randomUUID(),
      name: `Server ${i + 1}`,
      playing: Math.floor(Math.random() * 50),
      maxPlayers: 50,
      ping: Math.floor(Math.random() * 200),
      fps: Math.floor(Math.random() * 60) + 30,
      version: '1.0.0',
    }));
    loadingServers = false;
  }

  async function handleLaunch() {
    launching = true;
    try {
      const response = await launcherStore.launchGame({
        placeId,
        jobId: undefined,
        gameInstanceId: undefined,
        isPlayTogether: false,
        customArgs: [],
      });
      
      if (response.success) {
        notifications.success('Game Launched', `Joining ${gameInfo?.name ?? 'game'}...`);
      } else {
        notifications.error('Launch Failed', response.error ?? 'Unknown error');
      }
    } catch (err) {
      notifications.error('Launch Failed', err instanceof Error ? err.message : 'Unknown error');
    } finally {
      launching = false;
    }
  }

  function formatNumber(num: number): string {
    return new Intl.NumberFormat().format(num);
  }

  function formatCompactNumber(num: number): string {
    return new Intl.NumberFormat('en-US', {
      notation: 'compact',
      compactDisplay: 'short',
      maximumFractionDigits: 1,
    }).format(num);
  }
</script>

<div class="min-h-screen flex flex-col">
  <header class="sticky top-0 z-[100] bg-base-100/80 backdrop-blur-lg border-b border-base-300">
    <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
      <div class="flex items-center justify-between h-16">
        <a href="/" class="flex items-center gap-2" data-sveltekit-preload-data="hover">
          <div class="p-2 rounded-xl bg-primary/10 text-primary">
            <Icon name="gamepad-2" class="w-6 h-6" />
          </div>
          <span class="font-bold text-xl text-base-content">RuaS</span>
        </a>
        <Button variant="ghost" size="sm" leftIcon="arrow-left" onclick={() => goto('/')}>
          Back
        </Button>
      </div>
    </div>
  </header>

  <main class="flex-1 max-w-7xl mx-auto w-full px-4 sm:px-6 lg:px-8 py-6">
    {#if gameInfo}
      <div class="space-y-6 animate-fade-in">
        <!-- Game Header -->
        <div class="flex flex-col lg:flex-row gap-6">
          <div class="relative lg:w-96 flex-shrink-0">
            <div class="aspect-video rounded-2xl overflow-hidden bg-base-200">
              {#if gameInfo.thumbnailUrl}
                <img
                  src={gameInfo.thumbnailUrl}
                  alt={gameInfo.name}
                  class="w-full h-full object-cover"
                />
              {:else}
                <div class="w-full h-full flex items-center justify-center">
                  <Icon name="gamepad-2" class="w-16 h-16 text-base-content/20" />
                </div>
              {/if}
            </div>
          </div>

          <div class="flex-1 min-w-0 space-y-4">
            <div>
              <div class="flex items-center gap-3 mb-2">
                <Badge variant="neutral">{gameInfo.genre ?? 'Unknown'}</Badge>
                <Badge variant="outline">Place ID: {gameInfo.placeId}</Badge>
              </div>
              <h1 class="text-3xl font-bold text-base-content">{gameInfo.name}</h1>
              <p class="text-base-content/70 mt-1">by {gameInfo.creatorName}</p>
            </div>

            <div class="flex flex-wrap items-center gap-4 text-sm text-base-content/70">
              <span class="flex items-center gap-1">
                <Icon name="users" class="w-4 h-4" />
                {formatCompactNumber(gameInfo.playing)} playing
              </span>
              <span class="flex items-center gap-1">
                <Icon name="eye" class="w-4 h-4" />
                {formatCompactNumber(gameInfo.visits)} visits
              </span>
              <span class="flex items-center gap-1">
                <Icon name="heart" class="w-4 h-4" />
                {formatCompactNumber(gameInfo.favorites)}
              </span>
            </div>

            <div class="flex flex-wrap items-center gap-3 pt-2">
              <LaunchButton 
                placeId={placeId} 
                size="lg" 
                class="w-full sm:w-auto"
                disabled={launching}
              />
              <Button variant="secondary" size="lg" leftIcon="refresh-cw" onclick={loadServers} disabled={loadingServers}>
                Refresh Servers
              </Button>
              <Button variant="ghost" size="lg" leftIcon="external-link" onclick={() => window.open(`https://www.roblox.com/games/${placeId}`, '_blank')}>
                Open on Roblox
              </Button>
            </div>
          </div>
        </div>

        <!-- Servers -->
        <div>
          <div class="flex items-center justify-between mb-4">
            <h2 class="text-lg font-semibold text-base-content">Available Servers</h2>
            <Button variant="ghost" size="sm" leftIcon="refresh-cw" onclick={loadServers} disabled={loadingServers}>
              Refresh
            </Button>
          </div>
          <ServerList 
            game={gameInfo} 
            servers={servers} 
            loading={loadingServers}
            onJoin={(jobId) => {}}
          />
        </div>
      </div>
    {/if}
  </main>
</div>