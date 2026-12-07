<!-- Home / Dashboard Page -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { themeStore } from '$lib/stores/theme';
  import { launcherStore, isLaunching, activeProcesses } from '$lib/stores/launcher';
  import { updaterStore, updateAvailable, updateInfo, isChecking } from '$lib/stores/updater';
  import { notifications } from '$lib/stores/notifications';
  import { updaterSettings } from '$lib/stores/settings';
  import Card from '$lib/components/ui/Card.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Tabs from '$lib/components/ui/Tabs.svelte';
  import GameCard from '$lib/components/launcher/GameCard.svelte';
  import RobloxStatus from '$lib/components/launcher/RobloxStatus.svelte';
  import LaunchButton from '$lib/components/launcher/LaunchButton.svelte';
  import UpdateBanner from '$lib/components/updater/UpdateBanner.svelte';
  import type { GameCardData } from '$lib/types';

  let quickLaunchPlaceId = $state('');
  let activeTab = $state('dashboard');

  const tabs = [
    { id: 'dashboard', label: 'Dashboard', icon: 'home' },
    { id: 'launch', label: 'Quick Launch', icon: 'play' },
    { id: 'processes', label: 'Active Games', icon: 'activity' },
  ];

  const popularGames: GameCardData[] = [
    { placeId: 1818, name: 'Work at a Pizza Place', playing: 12500, visits: 4.2e9, genre: 'Town & City' },
    { placeId: 2753915549, name: 'Blox Fruits', playing: 85000, visits: 28e9, genre: 'Adventure' },
    { placeId: 6872274481, name: 'Pet Simulator X', playing: 45000, visits: 12e9, genre: 'Simulation' },
    { placeId: 3233893879, name: 'Tower of Hell', playing: 28000, visits: 18e9, genre: 'Obby' },
    { placeId: 258258996, name: 'Arsenal', playing: 15000, visits: 8.5e9, genre: 'FPS' },
    { placeId: 4716045691, name: 'Doors', playing: 22000, visits: 6.2e9, genre: 'Horror' },
  ];

  const recentPlaces: GameCardData[] = [
    { placeId: 1818, name: 'Work at a Pizza Place' },
    { placeId: 2753915549, name: 'Blox Fruits' },
    { placeId: 6872274481, name: 'Pet Simulator X' },
  ];

  function parsePlaceId(): number | null {
    const placeId = Number.parseInt(quickLaunchPlaceId, 10);
    return Number.isInteger(placeId) && placeId > 0 ? placeId : null;
  }

  async function handleQuickLaunch() {
    const placeId = parsePlaceId();
    if (!placeId) {
      notifications.error('Invalid Place ID', 'Enter a valid Roblox Place ID');
      return;
    }

    const response = await launcherStore.launchGame({
      placeId,
      isPlayTogether: false,
      customArgs: [],
    });

    if (response.success) {
      if (response.pid == null) {
        notifications.success('Opening Roblox', 'Game link handed off to the Roblox client');
      } else {
        notifications.success('Game Launched', `Joining place ${placeId}...`);
      }
      quickLaunchPlaceId = '';
    } else {
      notifications.error('Launch Failed', response.error ?? 'Unknown error');
    }
  }

  async function handleKillProcess(pid: number) {
    const killed = await launcherStore.killProcess(pid);
    if (!killed) notifications.error('Could Not End Process', `PID ${pid} is still running`);
  }

  async function handleKillAll() {
    const count = await launcherStore.killAllProcesses();
    notifications.info('Games Closed', `${count} process${count === 1 ? '' : 'es'} ended`);
  }

  async function checkUpdates() {
    const info = await updaterStore.checkUpdates();
    if (info.available) {
      notifications.info('Update Available', `Version ${info.latestVersion} is ready`);
    } else {
      notifications.success('Up to Date', 'You are running the latest version');
    }
  }

  onMount(async () => {
    void updaterStore.initListeners();
    await launcherStore.detectRoblox();
    await launcherStore.getProcesses();
    await updaterStore.checkUpdates();
  });
</script>

<div class="min-h-screen flex flex-col">
  <UpdateBanner />

  <header class="sticky top-0 z-[100] bg-base-100/80 backdrop-blur-lg border-b border-base-300">
    <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
      <div class="flex items-center justify-between gap-3 h-16">
        <div class="flex items-center gap-4 min-w-0">
          <a href="/" class="flex items-center gap-2 flex-shrink-0">
            <div class="p-2 rounded-xl bg-primary/10 text-primary">
              <Icon name="gamepad-2" class="w-6 h-6" />
            </div>
            <span class="font-bold text-xl text-base-content">RuaS</span>
          </a>

          <Tabs
            {tabs}
            {activeTab}
            onChange={tabId => (activeTab = tabId)}
            variant="soft"
            class="hidden md:block"
          />
        </div>

        <div class="flex items-center gap-2">
          <Button
            variant="ghost"
            size="sm"
            leftIcon={$themeStore === 'dark' ? 'sun' : 'moon'}
            onclick={() => themeStore.toggle()}
            aria-label="Toggle theme"
          >
            Theme
          </Button>

          <Button
            variant="primary"
            size="sm"
            leftIcon="refresh-cw"
            loading={$isChecking}
            onclick={checkUpdates}
          >
            Check Updates
          </Button>

          <Button variant="ghost" size="sm" leftIcon="settings" onclick={() => goto('/settings')}>
            Settings
          </Button>
        </div>
      </div>

      <div class="md:hidden pb-2">
        <Tabs {tabs} {activeTab} onChange={tabId => (activeTab = tabId)} variant="soft" />
      </div>
    </div>
  </header>

  <main class="flex-1 max-w-7xl mx-auto w-full px-4 sm:px-6 lg:px-8 py-6">
    {#if activeTab === 'dashboard'}
      <div class="space-y-6 animate-fade-in">
        <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
          <div>
            <h1 class="text-3xl font-bold text-base-content">Welcome back</h1>
            <p class="text-base-content/70 mt-1">Launch your favourite Roblox games instantly</p>
          </div>
          <div class="aura aura-sm aura-block">
            <LaunchButton placeId={1818} size="lg" />
          </div>
        </div>

        <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
          <RobloxStatus />

          <Card padding="md" tilt>
            <div class="flex items-center justify-between">
              <div>
                <p class="text-sm text-base-content/70">Update Channel</p>
                <p class="font-semibold text-base-content capitalize">{$updaterSettings.channel}</p>
              </div>
              <div class="p-2 rounded-xl bg-primary/10 text-primary">
                <Icon name="git-branch" class="w-5 h-5" />
              </div>
            </div>
          </Card>

          <Card padding="md" tilt>
            <div class="flex items-center justify-between">
              <div>
                <p class="text-sm text-base-content/70">Version</p>
                <p class="font-semibold text-base-content font-mono">
                  {$updateInfo?.currentVersion ?? '0.1.0'}
                </p>
              </div>
              {#if $updateAvailable}
                <Badge variant="success" dot>Update Ready</Badge>
              {:else}
                <Badge variant="neutral">Up to Date</Badge>
              {/if}
            </div>
          </Card>
        </div>

        <Card padding="lg">
          <h2 class="text-lg font-semibold text-base-content mb-4">Quick Launch</h2>
          <div class="flex flex-col sm:flex-row gap-3">
            <Input
              type="number"
              placeholder="Enter Place ID (e.g. 1818)"
              value={quickLaunchPlaceId}
              onChange={value => (quickLaunchPlaceId = value)}
              class="flex-1"
              leftIcon="search"
            />
            <Button
              variant="primary"
              size="md"
              leftIcon="play"
              onclick={handleQuickLaunch}
              disabled={!quickLaunchPlaceId || $isLaunching}
            >
              Launch Game
            </Button>
          </div>
          <p class="text-xs text-base-content/60 mt-2">
            Find Place IDs in the game URL: roblox.com/games/<span class="font-mono">PLACE_ID</span>/game-name
          </p>
        </Card>

        <div>
          <div class="flex items-center justify-between mb-4">
            <h2 class="text-lg font-semibold text-base-content">Popular Games</h2>
          </div>
          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            {#each popularGames as game (game.placeId)}
              <GameCard {game} onclick={() => goto(`/launch/${game.placeId}`)} />
            {/each}
          </div>
        </div>
      </div>

    {:else if activeTab === 'launch'}
      <div class="animate-fade-in">
        <h1 class="text-3xl font-bold text-base-content mb-6">Quick Launch</h1>

        <Card padding="lg" class="max-w-2xl">
          <h2 class="text-lg font-semibold text-base-content mb-4">Launch by Place ID</h2>

          <div class="space-y-4">
            <div>
              <label class="font-medium text-base-content block mb-1" for="quick-place-id">Place ID</label>
              <Input
                id="quick-place-id"
                type="number"
                placeholder="1818"
                value={quickLaunchPlaceId}
                onChange={value => (quickLaunchPlaceId = value)}
                leftIcon="hash"
              />
            </div>

            <div class="flex flex-wrap gap-3 pt-2">
              <LaunchButton placeId={parsePlaceId() ?? 0} size="lg" class="flex-1" disabled={!parsePlaceId()} />
              <Button variant="secondary" size="lg" leftIcon="refresh" onclick={() => (quickLaunchPlaceId = '')}>
                Clear
              </Button>
            </div>
          </div>
        </Card>

        <div class="mt-8">
          <h2 class="text-lg font-semibold text-base-content mb-4">Recent Places</h2>
          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            {#each recentPlaces as game (game.placeId)}
              <Card
                variant="interactive"
                padding="md"
                tilt
                onclick={() => goto(`/launch/${game.placeId}`)}
              >
                <div class="flex items-center gap-3">
                  <div class="p-2 rounded-lg bg-primary/10 text-primary">
                    <Icon name="gamepad-2" class="w-5 h-5" />
                  </div>
                  <div class="flex-1 min-w-0">
                    <p class="font-medium text-base-content truncate">{game.name}</p>
                    <p class="text-sm text-base-content/50 font-mono">{game.placeId}</p>
                  </div>
                  <Icon name="chevron-right" class="w-5 h-5 text-base-content/30" />
                </div>
              </Card>
            {/each}
          </div>
        </div>
      </div>

    {:else}
      <div class="animate-fade-in">
        <div class="flex items-center justify-between mb-6">
          <h1 class="text-3xl font-bold text-base-content">Active Games</h1>
          <Button
            variant="secondary"
            size="sm"
            leftIcon="x"
            onclick={handleKillAll}
            disabled={$activeProcesses.length === 0}
          >
            Kill All ({$activeProcesses.length})
          </Button>
        </div>

        {#if $activeProcesses.length > 0}
          <div class="space-y-3" role="list">
            {#each $activeProcesses as process (process.pid)}
              <Card padding="md" tilt>
                <div class="flex items-center justify-between gap-4">
                  <div class="flex items-center gap-4 min-w-0">
                    <div class="p-2 rounded-xl bg-primary/10 text-primary">
                      <Icon name="gamepad-2" class="w-5 h-5" />
                    </div>
                    <div class="min-w-0">
                      <p class="font-medium text-base-content">
                        Place ID: <span class="font-mono">{process.placeId ?? 'Unknown'}</span>
                      </p>
                      <p class="text-sm text-base-content/70">
                        PID: <span class="font-mono">{process.pid}</span>
                      </p>
                    </div>
                  </div>
                  <div class="flex items-center gap-2 flex-shrink-0">
                    <Badge variant="success" dot>Running</Badge>
                    <Button
                      variant="ghost"
                      size="sm"
                      leftIcon="x"
                      onclick={() => handleKillProcess(process.pid)}
                      aria-label={`End process ${process.pid}`}
                    >
                      End
                    </Button>
                  </div>
                </div>
              </Card>
            {/each}
          </div>
        {:else}
          <Card padding="lg" class="text-center">
            <Icon name="gamepad-2" class="w-16 h-16 text-base-content/20 mx-auto mb-4" />
            <h2 class="text-xl font-semibold text-base-content mb-2">No Active Games</h2>
            <p class="text-base-content/70 mb-6">Launch a game to see it here</p>
            <div class="flex justify-center">
              <LaunchButton placeId={1818} size="lg" />
            </div>
          </Card>
        {/if}
      </div>
    {/if}
  </main>
</div>
