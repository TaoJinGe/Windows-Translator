<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import {
    checkAppUpdate,
    closeAppUpdate,
    getAppVersion,
    installAppUpdate,
    type AppUpdate,
    type AppUpdateProgress
  } from "../services/appUpdate";
  import { normalizeError } from "../utils/text";

  let currentVersion = "";
  let versionLoaded = false;
  let checking = false;
  let installing = false;
  let statusMessage = "";
  let statusIsError = false;
  let availableUpdate: AppUpdate | null = null;

  onMount(() => {
    void loadVersion();
  });

  onDestroy(() => {
    if (availableUpdate && !installing && !checking) {
      void closeAppUpdate(availableUpdate).catch(() => {});
    }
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

  async function discardUpdate(): Promise<void> {
    const update = availableUpdate;
    availableUpdate = null;

    if (update) {
      await closeAppUpdate(update).catch(() => {});
    }
  }

  async function check(): Promise<void> {
    if (checking || installing) {
      return;
    }

    checking = true;
    statusIsError = false;
    statusMessage = "正在检查更新…";
    await discardUpdate();

    try {
      const result = await checkAppUpdate();
      availableUpdate = result;

      if (result) {
        currentVersion = result.currentVersion;
        statusMessage = `发现新版本 v${result.version}。`;
      } else {
        statusMessage = currentVersion
          ? `当前已是最新版本（v${currentVersion}）。`
          : "当前已是最新版本。";
      }
    } catch (error) {
      statusIsError = true;
      statusMessage = normalizeError(error);
    } finally {
      checking = false;
    }
  }

  async function install(): Promise<void> {
    if (!availableUpdate || installing) {
      return;
    }

    const update = availableUpdate;
    installing = true;
    statusIsError = false;
    statusMessage = "正在下载更新…";

    let downloaded = 0;
    let total = 0;

    try {
      await installAppUpdate(update, (event: AppUpdateProgress) => {
        if (event.event === "Started") {
          downloaded = 0;
          total = event.data.contentLength ?? 0;
          statusMessage =
            total > 0 ? "正在下载更新… 0%" : "正在下载更新…";
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          statusMessage =
            total > 0
              ? `正在下载更新… ${Math.min(100, Math.round((downloaded / total) * 100))}%`
              : `正在下载更新… ${formatMegabytes(downloaded)}`;
        } else {
          statusMessage = "下载完成，正在安装更新，应用将自动重启…";
        }
      });
      statusMessage = "更新已安装，正在重启应用…";
    } catch (error) {
      statusIsError = true;
      statusMessage = normalizeError(error);
      installing = false;
    }
  }

  function formatMegabytes(bytes: number): string {
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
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
    <button type="button" on:click={check} disabled={checking || installing}>
      {checking ? "检查中…" : "检查更新"}
    </button>
    {#if availableUpdate}
      <button type="button" on:click={install} disabled={installing}>
        {installing ? "更新中…" : "下载并安装更新"}
      </button>
    {/if}
  </div>
  {#if statusMessage}
    <p class={statusIsError ? "error" : "status"} aria-live="polite">{statusMessage}</p>
  {/if}
</section>
