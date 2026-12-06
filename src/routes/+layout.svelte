<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { themeStore } from '$lib/stores/theme';
  import { page } from '$app/state';

  onMount(() => {
    themeStore.init();
  });
</script>

<div class="min-h-screen flex flex-col">
  <slot />
</div>