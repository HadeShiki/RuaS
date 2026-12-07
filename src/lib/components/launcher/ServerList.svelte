<!-- Server List Component -->
<script lang="ts">
  import type { GameCardData, GameServer } from '$lib/types';
  import Card from '$lib/components/ui/Card.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Progress from '$lib/components/ui/Progress.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { launcherStore } from '$lib/stores/launcher';
  import { notifications } from '$lib/stores/notifications';

  let {
    game,
    servers = [],
    onJoin,
    loading = false,
    class: className,
  }: {
    game: GameCardData;
    servers?: GameServer[];
    onJoin?: (jobId: string) => void;
    loading?: boolean;
    class?: string;
  } = $props();

  function capacityVariant(server: GameServer): 'success' | 'warning' | 'error' {
    if (!server.maxPlayers || server.playing === undefined) return 'success';
    const ratio = server.playing / server.maxPlayers;
    if (ratio > 0.9) return 'error';
    if (ratio > 0.7) return 'warning';
    return 'success';
  }

  async function handleJoin(server: GameServer) {
    if (!server.jobId) return;

    const response = await launcherStore.launchGame({
      placeId: game.placeId,
      jobId: server.jobId,
      isPlayTogether: false,
      customArgs: [],
    });

    if (response.success) {
      notifications.success('Joining Server', 'Connecting to the selected server...');
      onJoin?.(server.jobId);
    } else {
      notifications.error('Join Failed', response.error ?? 'Unknown error');
    }
  }
</script>

<div class={className ?? ''}>
  {#if loading}
    <div class="space-y-3" role="status" aria-label="Loading servers">
      {#each Array(3) as _, index (index)}
        <Card padding="md">
          <div class="flex gap-4 animate-pulse">
            <div class="w-24 h-14 rounded-lg bg-base-200"></div>
            <div class="flex-1 space-y-3">
              <div class="h-4 w-3/4 bg-base-200 rounded"></div>
              <div class="h-3 w-1/2 bg-base-200 rounded"></div>
            </div>
          </div>
        </Card>
      {/each}
    </div>
  {:else if servers.length > 0}
    <div class="space-y-3" role="list" aria-label="Available servers">
      {#each servers as server, index (server.jobId ?? server.id ?? index)}
        <Card padding="md" tilt>
          <div class="flex items-center justify-between gap-4">
            <div class="flex-1 min-w-0">
              <div class="flex items-center gap-2 mb-2">
                <span class="font-medium text-base-content truncate">
                  {server.name ?? server.jobId?.slice(0, 8) ?? `Server ${index + 1}`}
                </span>
                {#if server.ping !== undefined}
                  <Badge
                    variant={server.ping < 100 ? 'success' : server.ping < 200 ? 'warning' : 'error'}
                    size="sm"
                    dot
                  >
                    {server.ping}ms
                  </Badge>
                {/if}
              </div>

              <div class="flex flex-wrap items-center gap-4 text-sm text-base-content/70">
                <span class="flex items-center gap-1">
                  <Icon name="users" class="w-3 h-3" />
                  {server.playing ?? 0} / {server.maxPlayers ?? '?'}
                </span>
                {#if server.fps !== undefined}
                  <span class="flex items-center gap-1">
                    <Icon name="cpu" class="w-3 h-3" />
                    {server.fps} FPS
                  </span>
                {/if}
                {#if server.version}
                  <span class="flex items-center gap-1">
                    <Icon name="git-branch" class="w-3 h-3" />
                    v{server.version}
                  </span>
                {/if}
              </div>

              {#if server.maxPlayers && server.playing !== undefined}
                <div class="mt-2">
                  <Progress
                    value={server.playing}
                    max={server.maxPlayers}
                    size="sm"
                    variant={capacityVariant(server)}
                    label={`Capacity: ${server.playing}/${server.maxPlayers}`}
                  />
                </div>
              {/if}
            </div>

            <Button
              variant="primary"
              size="sm"
              leftIcon="log-in"
              onclick={() => handleJoin(server)}
              disabled={!server.jobId || (server.playing ?? 0) >= (server.maxPlayers ?? Infinity)}
            >
              Join
            </Button>
          </div>
        </Card>
      {/each}
    </div>
  {:else}
    <Card padding="lg" class="text-center">
      <Icon name="server-off" class="w-12 h-12 text-base-content/30 mx-auto mb-4" />
      <h3 class="font-semibold text-base-content mb-2">No Servers Found</h3>
      <p class="text-base-content/70">There are currently no public servers available for this game.</p>
    </Card>
  {/if}
</div>
