<!-- Diagnostics Settings Page -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { exportDiagnostics, getDiagnostics } from '$lib/api';
  import { notifications } from '$lib/stores/notifications';
  import type { DiagnosticsReport } from '$lib/types';
  import SettingsSection from '$lib/components/settings/SettingsSection.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';

  let isDesktop = $state(false);
  let loading = $state(true);
  let exporting = $state(false);
  let report = $state<DiagnosticsReport | null>(null);

  const rows = $derived(
    report
      ? [
          { label: 'RuaS version', value: report.appVersion, mono: true },
          { label: 'System', value: `${report.os} ${report.arch}`, mono: false },
          {
            label: 'Roblox executable',
            value: report.robloxPath ?? 'Not found',
            ok: Boolean(report.robloxPath),
            mono: true,
          },
          { label: 'Client version', value: report.robloxVersion ?? '—', ok: Boolean(report.robloxVersion), mono: true },
          {
            label: 'FastFlags file',
            value: report.fastflagsPath ?? 'Not created yet',
            ok: Boolean(report.fastflagsPath),
            mono: true,
          },
          {
            label: 'FastFlags written',
            value: `${report.fastflagCount} flag${report.fastflagCount === 1 ? '' : 's'}`,
            ok: report.fastflagCount > 0,
            mono: false,
          },
          {
            label: 'Flags backup',
            value: report.backupPath ?? 'No backup yet',
            ok: Boolean(report.backupPath),
            mono: true,
          },
          {
            label: 'Mods folder',
            value: `${report.modsDir} (${report.modCount} file${report.modCount === 1 ? '' : 's'})`,
            mono: true,
          },
          {
            label: 'Content folder',
            value: report.contentDir ?? 'Not found',
            ok: Boolean(report.contentDir),
            mono: true,
          },
          {
            label: 'Protocol handler',
            value: report.protocolHandler ? 'RuaS handles roblox://' : 'Not registered',
            ok: report.protocolHandler,
            mono: false,
          },
          {
            label: 'Multi-instance',
            value: report.multiInstance
              ? report.multiInstanceActive
                ? 'Enabled and active'
                : 'Enabled — waiting for a free lock'
              : 'Disabled',
            ok: report.multiInstanceActive,
            mono: false,
          },
          { label: 'Config folder', value: report.configDir ?? '—', mono: true },
          { label: 'Log folder', value: report.logDir ?? '—', mono: true },
        ]
      : []
  );

  async function load() {
    loading = true;
    try {
      report = await getDiagnostics();
    } catch (err) {
      notifications.error(
        'Could Not Read Diagnostics',
        err instanceof Error ? err.message : String(err)
      );
    } finally {
      loading = false;
    }
  }

  async function handleSaveReport() {
    exporting = true;
    try {
      const path = await exportDiagnostics();
      notifications.success('Report Saved', path);
      const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
      await revealItemInDir(path);
    } catch (err) {
      notifications.error('Could Not Save Report', err instanceof Error ? err.message : String(err));
    } finally {
      exporting = false;
    }
  }

  async function handleOpenLogs() {
    if (!report?.logDir) return;
    const { openPath } = await import('@tauri-apps/plugin-opener');
    await openPath(report.logDir);
  }

  onMount(() => {
    isDesktop = '__TAURI_INTERNALS__' in window;
    if (isDesktop) void load();
    else loading = false;
  });
</script>

<div class="space-y-8 animate-fade-in">
  {#if !isDesktop}
    <Card padding="md" class="bg-warning/5 border-warning/20">
      <div class="flex items-start gap-3">
        <Icon name="alert-triangle" class="w-5 h-5 text-warning flex-shrink-0 mt-0.5" />
        <p class="text-sm text-base-content/70">
          Diagnostics read files and Windows state, so they are only available in the desktop app.
        </p>
      </div>
    </Card>
  {:else}
    <SettingsSection
      title="System status"
      icon="activity"
      description="What RuaS can actually see on this PC right now"
    >
      <div class="space-y-3">
        <div class="flex flex-wrap gap-2">
          <Button
            variant="secondary"
            size="sm"
            leftIcon="refresh-cw"
            onclick={load}
            disabled={loading}
            loading={loading}
          >
            Refresh
          </Button>
          <Button
            variant="primary"
            size="sm"
            leftIcon="save"
            onclick={handleSaveReport}
            disabled={!report || exporting}
            loading={exporting}
          >
            Save Report
          </Button>
          <Button
            variant="ghost"
            size="sm"
            leftIcon="folder-open"
            onclick={handleOpenLogs}
            disabled={!report?.logDir}
          >
            Open Logs
          </Button>
        </div>

        {#if report?.lastLaunchFailed}
          <Card padding="sm" class="bg-error/5 border-error/20">
            <div class="flex items-start gap-3">
              <Icon name="alert-triangle" class="w-5 h-5 text-error flex-shrink-0 mt-0.5" />
              <div>
                <p class="font-medium text-base-content">Last launch failed</p>
                <p class="text-sm text-base-content/70 mt-1">
                  The Roblox client did not appear after the most recent launch — check fast flags on the
                  Tweaks page.
                </p>
              </div>
            </div>
          </Card>
        {/if}

        {#if report}
          <dl class="divide-y divide-base-300 rounded-xl border border-base-300">
            {#each rows as row (row.label)}
              <div class="flex flex-col sm:flex-row sm:items-center gap-1 sm:gap-4 px-3 py-2.5">
                <dt class="text-sm text-base-content/60 sm:w-44 shrink-0">{row.label}</dt>
                <dd
                  class="text-sm text-base-content {row.mono ? 'font-mono break-all' : ''} flex items-center gap-2 min-w-0"
                >
                  {#if row.ok !== undefined}
                    <span
                      class="inline-block w-1.5 h-1.5 rounded-full flex-shrink-0 {row.ok
                        ? 'bg-success'
                        : 'bg-base-content/30'}"
                      aria-hidden="true"
                    ></span>
                  {/if}
                  <span class="truncate">{row.value}</span>
                </dd>
              </div>
            {/each}
          </dl>
        {/if}
      </div>
    </SettingsSection>
  {/if}
</div>
