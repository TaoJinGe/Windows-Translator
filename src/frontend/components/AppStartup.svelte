<script lang="ts">
  import { onMount } from "svelte";
  import { showMainWindow } from "../services/showMainWindowApi";
  import { shouldShowMainWindowOnStartup } from "../services/shouldShowMainWindowOnStartupApi";
  import { loadSettings } from "../stores/loadSettings";

  onMount(() => {
    void initializeWindow();
  });

  async function initializeWindow(): Promise<void> {
    try {
      await loadSettings();
    } catch (error) {
      console.error(error);
    }

    let showWindow = true;
    try {
      showWindow = await shouldShowMainWindowOnStartup();
    } catch (error) {
      console.error(error);
    }

    if (showWindow) {
      await showMainWindow();
    }
  }
</script>
