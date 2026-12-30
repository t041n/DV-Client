<script lang="ts">
  import { launcher } from "../../state/launcher.svelte";
  import {
    Map,
    X,
    RefreshCw,
    Archive,
    Trash2,
    Download,
    Sparkles,
    FolderOpen,
  } from "lucide-svelte";

  let { open = $bindable(false) }: { open: boolean } = $props();
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/85 backdrop-blur-md animate-in fade-in">
    <div class="w-full max-w-2xl max-h-[85vh] p-6 rounded-3xl bg-[#0f111a] border border-white/15 shadow-2xl flex flex-col space-y-4">
      <div class="flex items-center justify-between pb-3 border-b border-white/10 shrink-0">
        <div class="flex items-center gap-2.5">
          <div class="w-9 h-9 rounded-xl bg-emerald-500/20 border border-emerald-500/30 flex items-center justify-center text-emerald-400">
            <Map class="w-5 h-5" />
          </div>
          <div>
            <h3 class="text-base font-bold text-white">Singleplayer World Saves</h3>
            <p class="text-xs text-neutral-400">Manage worlds and create instant 1-click .zip backups</p>
          </div>
        </div>
        <button
          onclick={() => (open = false)}
          class="p-2 rounded-xl hover:bg-white/10 text-neutral-400 hover:text-white transition-all cursor-pointer"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <div class="flex-1 overflow-y-auto space-y-3 min-h-[220px]">
        {#if launcher.isLoadingWorlds}
          <div class="py-12 flex flex-col items-center justify-center gap-2.5 text-neutral-400">
            <RefreshCw class="w-6 h-6 animate-spin text-emerald-400" />
            <span class="text-xs">Scanning saves folder...</span>
          </div>
        {:else if launcher.worlds.length === 0}
          <div class="py-12 text-center text-xs text-neutral-400 space-y-2">
            <Map class="w-8 h-8 mx-auto text-neutral-500" />
            <p>No world saves found in this profile yet.</p>
            <p class="text-neutral-500">Launch Minecraft and start a world to see it here!</p>
          </div>
        {:else}
          {#each launcher.worlds as world}
            <div class="p-4 rounded-2xl bg-white/[0.03] border border-white/8 hover:border-white/16 transition-all flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div class="flex items-center gap-3 min-w-0">
                {#if world.icon_base64}
                  <img src={world.icon_base64} alt={world.name} class="w-12 h-12 rounded-xl object-cover border border-white/10 shrink-0" />
                {:else}
                  <div class="w-12 h-12 rounded-xl bg-white/5 border border-white/10 flex items-center justify-center text-neutral-400 shrink-0">
                    <Map class="w-6 h-6" />
                  </div>
                {/if}
                <div class="min-w-0">
                  <h4 class="text-sm font-bold text-white truncate">{world.name}</h4>
                  <div class="flex items-center gap-2 text-[11px] font-mono text-neutral-400 mt-0.5">
                    <span>Folder: {world.folder_name}</span>
                    <span>•</span>
                    <span>{(world.size_bytes / (1024 * 1024)).toFixed(1)} MB</span>
                  </div>
                </div>
              </div>

              <div class="flex items-center gap-2 shrink-0">
                <button
                  onclick={() => launcher.backupWorld(world.folder_name)}
                  disabled={world.isBackingUp}
                  title="Create zip backup in backups directory"
                  class="px-3 py-1.5 rounded-xl bg-emerald-500/20 hover:bg-emerald-500/30 border border-emerald-500/30 text-emerald-300 text-xs font-bold flex items-center gap-1.5 transition-all cursor-pointer disabled:opacity-50"
                >
                  {#if world.isBackingUp}
                    <div class="w-3.5 h-3.5 border-2 border-white/30 border-t-white rounded-full animate-spin"></div>
                    <span>Zipping...</span>
                  {:else}
                    <Archive class="w-3.5 h-3.5" />
                    <span>Backup .zip</span>
                  {/if}
                </button>

                <button
                  onclick={() => launcher.deleteWorld(world.folder_name)}
                  title="Delete save folder"
                  class="p-2 rounded-xl bg-white/5 hover:bg-rose-500/20 text-neutral-400 hover:text-rose-300 border border-white/10 transition-all cursor-pointer"
                >
                  <Trash2 class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          {/each}
        {/if}
      </div>

      <div class="pt-3 border-t border-white/10 flex flex-wrap justify-between items-center gap-2 shrink-0">
        <span class="text-xs text-neutral-400 font-mono">{launcher.worlds.length} worlds detected</span>
        <div class="flex items-center gap-2">
          <button
            onclick={() => launcher.importWorld()}
            class="px-3 py-1.5 rounded-xl bg-emerald-500/20 hover:bg-emerald-500/30 text-emerald-300 text-xs font-semibold flex items-center gap-1.5 transition-all cursor-pointer border border-emerald-500/30"
            title="Import a world save archive (.zip)"
          >
            <Download class="w-3.5 h-3.5" />
            <span>Import .zip</span>
          </button>
          <button
            onclick={() => launcher.importVanillaWorlds()}
            class="px-3 py-1.5 rounded-xl bg-white/5 hover:bg-white/10 text-neutral-300 hover:text-white text-xs font-semibold flex items-center gap-1.5 transition-all cursor-pointer border border-white/10"
            title="Import worlds from Vanilla Minecraft (%APPDATA%/.minecraft/saves)"
          >
            <Sparkles class="w-3.5 h-3.5 text-amber-400" />
            <span>Import Vanilla</span>
          </button>
          <button
            onclick={() => launcher.openInstanceSaves()}
            class="px-3 py-1.5 rounded-xl bg-white/5 hover:bg-white/10 text-neutral-200 hover:text-white text-xs font-semibold flex items-center gap-1.5 transition-all cursor-pointer border border-white/10"
          >
            <FolderOpen class="w-3.5 h-3.5" />
            <span>Open Saves Folder</span>
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}
