<script lang="ts">
  import { launcher } from "../../state/launcher.svelte";
  import {
    Camera,
    X,
    RefreshCw,
    Image,
    Trash2,
    FolderOpen,
  } from "lucide-svelte";

  let { open = $bindable(false) }: { open: boolean } = $props();
  let selectedPreviewImage = $state<string | null>(null);
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/85 backdrop-blur-md animate-in fade-in">
    <div class="w-full max-w-4xl max-h-[90vh] p-6 rounded-3xl bg-[#0f111a] border border-white/15 shadow-2xl flex flex-col space-y-4">
      <div class="flex items-center justify-between pb-3 border-b border-white/10 shrink-0">
        <div class="flex items-center gap-2.5">
          <div class="w-9 h-9 rounded-xl bg-amber-500/20 border border-amber-500/30 flex items-center justify-center text-amber-400">
            <Camera class="w-5 h-5" />
          </div>
          <div>
            <h3 class="text-base font-bold text-white">In-Game Screenshot Gallery</h3>
            <p class="text-xs text-neutral-400">View and inspect F2 captures from your gameplay</p>
          </div>
        </div>
        <button
          onclick={() => (open = false)}
          class="p-2 rounded-xl hover:bg-white/10 text-neutral-400 hover:text-white transition-all cursor-pointer"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <div class="flex-1 overflow-y-auto min-h-[300px]">
        {#if launcher.isLoadingScreenshots}
          <div class="py-16 flex flex-col items-center justify-center gap-2.5 text-neutral-400">
            <RefreshCw class="w-6 h-6 animate-spin text-amber-400" />
            <span class="text-xs">Loading screenshots...</span>
          </div>
        {:else if launcher.screenshots.length === 0}
          <div class="py-16 text-center text-xs text-neutral-400 space-y-2">
            <Camera class="w-10 h-10 mx-auto text-neutral-500" />
            <p>No screenshots taken yet in this profile.</p>
            <p class="text-neutral-500">Press <strong>F2</strong> inside Minecraft to take a screenshot!</p>
          </div>
        {:else}
          <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-3">
            {#each launcher.screenshots as shot}
              <div class="group relative rounded-2xl overflow-hidden bg-black/40 border border-white/10 hover:border-amber-400/40 transition-all flex flex-col">
                {#if shot.thumbnail_base64}
                  <!-- svelte-ignore a11y_click_events_have_key_events -->
                  <!-- svelte-ignore a11y_no_static_element_interactions -->
                  <div
                    onclick={() => (selectedPreviewImage = shot.thumbnail_base64)}
                    class="relative aspect-video overflow-hidden cursor-zoom-in"
                  >
                    <img
                      src={shot.thumbnail_base64}
                      alt={shot.filename}
                      class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-200"
                    />
                    <div class="absolute inset-0 bg-black/20 group-hover:bg-transparent transition-colors flex items-center justify-center opacity-0 group-hover:opacity-100">
                      <span class="px-2 py-1 rounded bg-black/70 text-white text-[10px] font-bold">Zoom</span>
                    </div>
                  </div>
                {:else}
                  <div class="aspect-video bg-white/5 flex items-center justify-center text-neutral-400">
                    <Image class="w-8 h-8" />
                  </div>
                {/if}
                <div class="p-2.5 flex items-center justify-between text-[11px] font-mono text-neutral-400">
                  <span class="truncate max-w-[120px]" title={shot.filename}>{shot.filename}</span>
                  <button
                    onclick={() => launcher.deleteScreenshot(shot.filename)}
                    title="Delete screenshot"
                    class="p-1 rounded text-neutral-400 hover:text-rose-400 transition-colors"
                  >
                    <Trash2 class="w-3.5 h-3.5" />
                  </button>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <div class="pt-3 border-t border-white/10 flex justify-between items-center shrink-0">
        <span class="text-xs text-neutral-400 font-mono">{launcher.screenshots.length} screenshots found</span>
        <button
          onclick={() => launcher.openInstanceScreenshots()}
          class="px-3.5 py-1.5 rounded-xl bg-white/5 hover:bg-white/10 text-neutral-200 hover:text-white text-xs font-semibold flex items-center gap-1.5 transition-all cursor-pointer border border-white/10"
        >
          <FolderOpen class="w-3.5 h-3.5" />
          <span>Open Screenshots Folder</span>
        </button>
      </div>
    </div>
  </div>
{/if}

{#if selectedPreviewImage}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    onclick={() => (selectedPreviewImage = null)}
    class="fixed inset-0 z-[60] flex items-center justify-center p-4 sm:p-8 bg-black/95 backdrop-blur-lg animate-in fade-in cursor-zoom-out"
  >
    <img
      src={selectedPreviewImage}
      alt="Screenshot Fullscreen Preview"
      class="max-w-full max-h-full rounded-2xl object-contain shadow-2xl border border-white/10"
    />
    <button
      onclick={() => (selectedPreviewImage = null)}
      class="absolute top-6 right-6 p-2 rounded-xl bg-white/10 hover:bg-white/20 text-white transition-all cursor-pointer"
    >
      <X class="w-6 h-6" />
    </button>
  </div>
{/if}
