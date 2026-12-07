<script lang="ts">
  import { onMount } from 'svelte';
  import { openPath } from '@tauri-apps/plugin-opener';
  import { discoverPlugins, getPluginsDirPath, type DiscoveredPlugin } from '../plugins/pluginLoader';
  import Segmented from './Segmented.svelte';

  export let enabledPluginIds: string[];
  export let onSetPluginEnabled: (id: string, enabled: boolean) => Promise<void>;
  export let onReload: () => Promise<void>;

  let plugins: DiscoveredPlugin[] = [];
  let pluginsDirPath: string | null = null;
  let loading = true;
  let reloading = false;

  const refresh = async () => {
    loading = true;
    [plugins, pluginsDirPath] = await Promise.all([discoverPlugins(), getPluginsDirPath()]);
    loading = false;
  };

  onMount(refresh);

  const reload = async () => {
    reloading = true;
    await onReload();
    await refresh();
    reloading = false;
  };

  const openPluginsFolder = () => {
    if (pluginsDirPath) void openPath(pluginsDirPath);
  };
</script>

<!-- Rendered inside Settings' "Plugins" group: one row per plugin, in the
     shared settings layout (styles/settings.css). -->
{#if loading}
  <p class="setting-message">Loading…</p>
{:else if plugins.length === 0}
  <div class="setting">
    <div class="setting-text">
      <span class="setting-label">No plugins installed</span>
    </div>
  </div>
{:else}
  {#each plugins as plugin (plugin.manifest.id)}
    <div class="setting">
      <div class="setting-text" title={plugin.manifest.description || undefined}>
        <span class="setting-label">{plugin.manifest.name || plugin.manifest.id}</span>
        {#if plugin.manifest.permissions?.length}
          <span class="setting-detail">Wants {plugin.manifest.permissions.join(', ')}</span>
        {/if}
      </div>
      <Segmented
        label={`Enable ${plugin.manifest.name || plugin.manifest.id}`}
        value={enabledPluginIds.includes(plugin.manifest.id)}
        disabled={!!plugin.error}
        onChange={(on) => void onSetPluginEnabled(plugin.manifest.id, on)}
      />
    </div>
    {#if plugin.error}
      <p class="setting-message error">{plugin.error}</p>
    {/if}
  {/each}
{/if}

<div class="setting">
  <div class="setting-text">
    <span class="setting-label">Plugins folder</span>
  </div>
  <div class="setting-controls">
    <button class="btn" on:click={openPluginsFolder} disabled={!pluginsDirPath}>Open</button>
    <button class="btn" on:click={reload} disabled={reloading}>{reloading ? 'Reloading…' : 'Reload'}</button>
  </div>
</div>

<style>
  .btn {
    height: 26px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: var(--text);
    font-size: 0.8rem;
    padding: 0 0.7rem;
    cursor: pointer;
    white-space: nowrap;
  }

  .btn:hover:not(:disabled) {
    background: var(--accent-soft, var(--panel-2));
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
