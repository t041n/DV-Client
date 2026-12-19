<script lang="ts">
  import { onMount } from "svelte";
  import { launcher } from "./state/launcher.svelte";

  // Layout components
  import Sidebar from "./components/layout/Sidebar.svelte";
  import Header from "./components/layout/Header.svelte";

  // Initial Play tab (loaded eagerly for instant startup)
  import PlayTab from "./components/tabs/PlayTab.svelte";

  // Secondary tabs (code-split via dynamic import to reduce initial bundle size)
  const loadProfilesTab = () => import("./components/tabs/ProfilesTab.svelte");
  const loadModStudioTab = () => import("./components/tabs/ModStudioTab.svelte");
  const loadSkinsTab = () => import("./components/tabs/SkinsTab.svelte");
  const loadSettingsTab = () => import("./components/tabs/SettingsTab.svelte");
  const loadConsoleTab = () => import("./components/tabs/ConsoleTab.svelte");
  const loadAboutTab = () => import("./components/tabs/AboutTab.svelte");

  // Modals & Overlays
  import AccountModal from "./components/modals/AccountModal.svelte";
  import CreateProfileModal from "./components/modals/CreateProfileModal.svelte";
  import UpdateModal from "./components/modals/UpdateModal.svelte";
  import Toast from "./components/common/Toast.svelte";

  onMount(async () => {
    await launcher.init();
  });
</script>

<svelte:window
  oncontextmenu={(e) => {
    e.preventDefault();
    e.stopPropagation();
    return false;
  }}
/>

<div
  class="flex h-screen w-screen overflow-hidden bg-[#08090d] text-white select-none font-sans"
>
  <!-- Left Navigation Sidebar -->
  <Sidebar />

  <!-- Main Application Body -->
  <div
    class="flex-1 flex flex-col min-w-0 h-full overflow-hidden bg-gradient-to-br from-[#08090d] to-[#0d0e14]"
  >
    <!-- Top Bar Header -->
    <Header />

    <!-- Tab View Router -->
    <main class="flex-1 overflow-hidden relative">
      {#if launcher.activeTab === "play"}
        <PlayTab />
      {:else if launcher.activeTab === "instances"}
        {#await loadProfilesTab() then { default: ProfilesTab }}
          <ProfilesTab />
        {/await}
      {:else if launcher.activeTab === "mods"}
        {#await loadModStudioTab() then { default: ModStudioTab }}
          <ModStudioTab />
        {/await}
      {:else if launcher.activeTab === "skins"}
        {#await loadSkinsTab() then { default: SkinsTab }}
          <SkinsTab />
        {/await}
      {:else if launcher.activeTab === "settings"}
        {#await loadSettingsTab() then { default: SettingsTab }}
          <SettingsTab />
        {/await}
      {:else if launcher.activeTab === "console"}
        {#await loadConsoleTab() then { default: ConsoleTab }}
          <ConsoleTab />
        {/await}
      {:else if launcher.activeTab === "about"}
        {#await loadAboutTab() then { default: AboutTab }}
          <AboutTab />
        {/await}
      {/if}
    </main>
  </div>

  <!-- Global Modals & Notifications -->
  <AccountModal />
  <CreateProfileModal />
  <UpdateModal />
  <Toast />
</div>
