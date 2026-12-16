<script lang="ts">
  import { onMount } from "svelte";
  import { checkForUpdates } from "../services/checkForUpdatesApi";
  import { getAppVersion } from "../services/getAppVersionApi";
  import { openReleasePage } from "../services/openReleasePageApi";
  import type { UpdateInfo } from "../types/update";
  import { normalizeError } from "../utils/text";

  let currentVersion = "";
  let versionLoaded = false;
  let checking = false;
  let opening = false;
  let statusMessage = "";
  let statusIsError = false;
  let updateInfo: UpdateInfo | null = null;

  onMount(() => {
    void loadVersion();
  });

  async function loadVersion(): Promise<void> {
    try {
      currentVersion = await getAppVersion();
    } catch (error) {
      currentVersion = "";
    } finally {
      versionLoaded = true;
    }
  }

  async function check(): Promise<void> {
    if (checking) {
      return;
    }

    checking = true;
    statusIsError = false;
    statusMessage = "正在检查更新…";
    updateInfo = null;

    try {
      const result = await checkForUpdates();
      updateInfo = result;
      currentVersion = result.currentVersion;

      if (result.updateAvailable) {
        statusMessage = `发现新版本 v${result.latestVersion}，可前往 GitHub Releases 下载。`;
      } else {
        statusMessage = `当前已是最新版本（v${result.latestVersion}）。`;
      }
    } catch (error) {
      statusIsError = true;
      statusMessage = normalizeError(error);
    } finally {
      checking = false;
    }
  }

  async function openRelease(): Promise<void> {
    if (!updateInfo?.updateAvailable || opening) {
      return;
    }

    opening = true;

    try {
      await openReleasePage(updateInfo.releaseUrl);
      statusIsError = false;
      statusMessage = "已打开发布页，请下载后手动安装。";
    } catch (error) {
      statusIsError = true;
      statusMessage = normalizeError(error);
    } finally {
      opening = false;
    }
  }
</script>

<section class="update-settings">
  <h2>更新</h2>
  <p class="muted">
    当前版本：{currentVersion
      ? `v${currentVersion}`
      : versionLoaded
        ? "仅在桌面应用中可用"
        : "读取中…"}
  </p>
  <div class="actions">
    <button type="button" on:click={check} disabled={checking}>
      {checking ? "检查中…" : "检查更新"}
    </button>
    {#if updateInfo?.updateAvailable}
      <button type="button" on:click={openRelease} disabled={opening}>
        {opening ? "打开中…" : "打开下载页"}
      </button>
    {/if}
  </div>
  {#if statusMessage}
    <p class={statusIsError ? "error" : "status"} aria-live="polite">{statusMessage}</p>
  {/if}
</section>
