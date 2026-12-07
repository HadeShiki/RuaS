<!-- Game Launch Page -->
<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import Card from '$lib/components/ui/Card.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import LaunchButton from '$lib/components/launcher/LaunchButton.svelte';
  import ServerList from '$lib/components/launcher/ServerList.svelte';
  import { formatCompactNumber } from '$lib/utils';
  import type { GameCardData, GameServer } from '$lib/types';

  const placeId = Number(page.params.placeId);

  let gameInfo = $state<GameCardData | null>(null);
  let servers = $state<GameServer[]>([]);
  let loadingServers = $state(true);

  async function loadServers() {
    loadingServers = true;
    servers = await fetchServers();
    loadingServers = false;
  }

  // Placeholder data source until a Roblox API client is wired up.
  async function fetchServers(): Promise<GameServer[]> {
    await new Promise(resolve => setTimeout(resolve, 300));
    return Array.from({ length: 5 }, (_, index) => ({
      jobId: crypto.randomUUID(),
      name: `Server ${index + 1}`,
      playing: Math.floor(Math.random() * 50),
      maxPlayers: 50,
      ping: Math.floor(Math.random() * 200),
      fps: Math.floor(Math.random() * 60) + 30,
      version: '1.0.0',
    }));
  }

  onMount(async () => {
    gameInfo = {
      placeId,
      name: `Place ${placeId}`,
      creatorName: 'Creator',
      playing: 0,
      visits: 0,
      favorites: 0,
      genre: 'Unknown',
    };

    await loadServers();
  });
</script>

<div class="min-h-screen flex flex-col">
  <header class="sticky top-0 z-[100] bg-base-100/80 backdrop-blur-lg border-b border-base-300">
    <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
      <div class="flex items-center justify-between h-16">
        <a href="/" class="flex items-center gap-2">
          <div class="p-2 rounded-xl bg-primary/10 text-primary">
            <Icon name="gamepad-2" class="w-6 h-6" />
          </div>
          <span class="font-bold text-xl text-base-content">RuaS</span>
        </a>
        <Button variant="ghost" size="sm" leftIcon="arrow-left" onclick={() => goto('/')}>Back</Button>
      </div>
    </div>
  </header>

  <main class="flex-1 max-w-7xl mx-auto w-full px-4 sm:px-6 lg:px-8 py-6">
    {#if gameInfo}
      <div class="space-y-6 animate-fade-in">
        <div class="flex flex-col lg:flex-row gap-6">
          <div class="relative lg:w-96 flex-shrink-0">
            <div class="aspect-video rounded-2xl overflow-hidden bg-base-200">
              {#if gameInfo.thumbnailUrl}
                <img src={gameInfo.thumbnailUrl} alt={gameInfo.name} class="w-full h-full object-cover" />
              {:else}
                <div class="w-full h-full flex items-center justify-center">
                  <Icon name="gamepad-2" class="w-16 h-16 text-base-content/20" />
                </div>
              {/if}
            </div>
          </div>

          <div class="flex-1 min-w-0 space-y-4">
            <div>
              <div class="flex flex-wrap items-center gap-3 mb-2">
                <Badge variant="neutral">{gameInfo.genre ?? 'Unknown'}</Badge>
                <Badge variant="primary">Place ID: {gameInfo.placeId}</Badge>
              </div>
              <h1 class="text-3xl font-bold text-base-content">{gameInfo.name}</h1>
              <p class="text-base-content/70 mt-1">by {gameInfo.creatorName ?? 'Unknown'}</p>
            </div>

            <div class="flex flex-wrap items-center gap-4 text-sm text-base-content/70">
              <span class="flex items-center gap-1">
                <Icon name="users" class="w-4 h-4" />
                {formatCompactNumber(gameInfo.playing ?? 0)} playing
              </span>
              <span class="flex items-center gap-1">
                <Icon name="eye" class="w-4 h-4" />
                {formatCompactNumber(gameInfo.visits ?? 0)} visits
              </span>
              <span class="flex items-center gap-1">
                <Icon name="heart" class="w-4 h-4" />
                {formatCompactNumber(gameInfo.favorites ?? 0)}
              </span>
            </div>

            <div class="flex flex-wrap items-center gap-3 pt-2">
              <LaunchButton {placeId} size="lg" class="w-full sm:w-auto" />
              <Button
                variant="secondary"
                size="lg"
                leftIcon="refresh-cw"
                onclick={loadServers}
                disabled={loadingServers}
                loading={loadingServers}
              >
                Refresh Servers
              </Button>
              <Button
                variant="ghost"
                size="lg"
                leftIcon="external-link"
                onclick={() => window.open(`https://www.roblox.com/games/${placeId}`, '_blank')}
              >
                Open on Roblox
              </Button>
            </div>
          </div>
        </div>

        <div>
          <div class="flex items-center justify-between mb-4">
            <h2 class="text-lg font-semibold text-base-content">Available Servers</h2>
            <Button variant="ghost" size="sm" leftIcon="refresh" onclick={loadServers} disabled={loadingServers}>
              Refresh
            </Button>
          </div>
          <ServerList game={gameInfo} {servers} loading={loadingServers} />
        </div>
      </div>
    {:else}
      <Card padding="lg" class="max-w-md mx-auto text-center">
        <Icon name="loader" class="w-8 h-8 mx-auto animate-spin text-primary mb-3" />
        <p class="text-base-content/70">Loading place {placeId}...</p>
      </Card>
    {/if}
  </main>
</div>
