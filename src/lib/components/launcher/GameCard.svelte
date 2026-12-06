<!-- Game Card Component -->
<script lang="ts">
  import type { GameInfo } from '$lib/types';
  import Card from '$lib/components/ui/Card.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Avatar from '$lib/components/ui/Avatar.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { formatCompactNumber, formatRelativeTime } from '$lib/utils';
  
  let { game, onClick, compact = false, class: className } = $props();
</script>

<Card variant="interactive" padding={compact ? 'sm' : 'md'} {onClick} {className}>
  <div class="flex gap-4">
    {#if game.thumbnailUrl}
      <div class="relative flex-shrink-0 w-24 h-14 md:w-32 md:h-18 rounded-lg overflow-hidden bg-base-200">
        <img
          src={game.thumbnailUrl}
          alt={game.name}
          class="w-full h-full object-cover"
          loading="lazy"
        />
      </div>
    {:else}
      <div class="relative flex-shrink-0 w-24 h-14 md:w-32 md:h-18 rounded-lg overflow-hidden bg-base-200 flex items-center justify-center">
        <Icon name="gamepad-2" class="w-8 h-8 text-base-content/30" />
      </div>
    {/if}

    <div class="flex-1 min-w-0 flex flex-col justify-between">
      <div>
        <div class="flex items-start gap-2">
          <h3 class="font-semibold text-base-content truncate">{game.name}</h3>
          {#if game.genre}
            <Badge variant="neutral" size="sm">{game.genre}</Badge>
          {/if}
        </div>
        
        {#if game.creatorName}
          <div class="flex items-center gap-2 mt-1 text-sm text-base-content/70">
            <Avatar size="xs" name={game.creatorName} />
            <span class="truncate">by {game.creatorName}</span>
          </div>
        {/if}
      </div>

      <div class="flex flex-wrap items-center gap-3 mt-3 text-xs text-base-content/50">
        <span class="flex items-center gap-1">
          <Icon name="users" class="w-3 h-3" />
          {formatCompactNumber(game.playing)} playing
        </span>
        <span class="flex items-center gap-1">
          <Icon name="eye" class="w-3 h-3" />
          {formatCompactNumber(game.visits)} visits
        </span>
        {#if game.favorites > 0}
          <span class="flex items-center gap-1">
            <Icon name="heart" class="w-3 h-3" />
            {formatCompactNumber(game.favorites)}
          </span>
        {/if}
      </div>
    </div>
  </div>
</Card>