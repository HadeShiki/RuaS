<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { browser } from '$app/environment';
  import { themeStore, systemTheme } from '$lib/stores/theme';
  import { uiSettings, advancedSettings } from '$lib/stores/settings';
  import { readableAccent } from '$lib/utils';
  import { notifications } from '$lib/stores/notifications';
  import Toast from '$lib/components/ui/Toast.svelte';

  let { children } = $props();

  const resolvedTheme = $derived($themeStore === 'system' ? $systemTheme : $themeStore);

  onMount(() => {
    themeStore.init();
  });

  $effect(() => {
    if (!browser) return;

    const root = document.documentElement;
    // The accent is used as `primary`, so derive a variant that stays readable on
    // this theme's surface and give it matching text instead of the palette default.
    const { color, content } = readableAccent(
      $uiSettings.accentColor,
      resolvedTheme === 'dark' ? '#050a14' : '#ffffff',
    );
    root.style.setProperty('--color-primary', color);
    root.style.setProperty('--color-primary-content', content);
    root.style.setProperty('--accent', $uiSettings.accentColor);
    root.dataset.compact = String($uiSettings.compactMode);
    root.dataset.animations = String($uiSettings.animationsEnabled);
    root.dataset.reducedMotion = String($uiSettings.reducedMotion);
  });

  $effect(() => {
    if (!browser) return;

    const css = $advancedSettings.customCss ?? '';
    let styleElement = document.getElementById('ruas-custom-css') as HTMLStyleElement | null;

    if (!styleElement) {
      styleElement = document.createElement('style');
      styleElement.id = 'ruas-custom-css';
      document.head.appendChild(styleElement);
    }

    styleElement.textContent = css;
  });
</script>

<div class="min-h-screen flex flex-col">
  {@render children?.()}
</div>

<div
  class="fixed bottom-4 right-4 z-[900] flex flex-col gap-2 w-[min(24rem,calc(100vw-2rem))]"
  aria-live="polite"
>
  {#each $notifications as toast (toast.id)}
    <Toast
      type={toast.type}
      title={toast.title}
      message={toast.message}
      duration={0}
      action={toast.action}
      onClose={() => notifications.remove(toast.id)}
    />
  {/each}
</div>
