<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import {
    checkAppUpdate,
    closeAppUpdate,
    discardAppUpdateInstaller,
    downloadAppUpdate,
    getAppVersion,
    launchAppUpdateInstaller,
    type AppUpdate,
    type AppUpdateProgress
  } from "../services/appUpdate";
  import { normalizeError } from "../utils/text";

  let currentVersion = "";
  let versionLoaded = false;
  let checking = false;
  let downloading = false;
  let downloaded = false;
  let installing = false;
  let statusMessage = "";
  let statusIsError = false;
  let availableUpdate: AppUpdate | null = null;
  let stagedInstallerId: string | null = null;
  let installerLaunched = false;

  onMount(() => {
    void loadVersion();
  });

  onDestroy(() => {
    if (availableUpdate && !installing && !checking && !downloading && !installerLaunched) {
      void discardUpdate();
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
    const stagingId = stagedInstallerId;
    availableUpdate = null;
    stagedInstallerId = null;
    downloaded = false;
    installerLaunched = false;

    if (stagingId) {
      await discardAppUpdateInstaller(stagingId).catch(() => {});
    }
    if (update) {
      await closeAppUpdate(update).catch(() => {});
    }
  }

  async function check(): Promise<void> {
    if (checking || downloading || installing || installerLaunched) {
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

  async function download(): Promise<void> {
    if (!availableUpdate || downloading || downloaded || installing) {
      return;
    }

    const update = availableUpdate;
    downloading = true;
    statusIsError = false;
    statusMessage = "正在下载更新…";

    let downloadedBytes = 0;
    let total = 0;

    try {
      const stagingId = await downloadAppUpdate(update, (event: AppUpdateProgress) => {
        if (event.event === "Started") {
          downloadedBytes = 0;
          total = event.data.contentLength ?? 0;
          statusMessage =
            total > 0 ? "正在下载更新… 0%" : "正在下载更新…";
        } else if (event.event === "Progress") {
          downloadedBytes += event.data.chunkLength;
          statusMessage =
            total > 0
              ? `正在下载更新… ${Math.min(100, Math.round((downloadedBytes / total) * 100))}%`
              : `正在下载更新… ${formatMegabytes(downloadedBytes)}`;
        } else {
          statusMessage = "下载完成，正在校验更新包…";
        }
      });
      stagedInstallerId = stagingId;
      downloaded = true;
      statusMessage = "下载完成，点击「安装」打开安装向导。";
    } catch (error) {
      statusIsError = true;
      statusMessage = normalizeError(error);
    } finally {
      downloading = false;
    }
  }

  async function install(): Promise<void> {
    if (!stagedInstallerId || installing) {
      return;
    }

    const stagingId = stagedInstallerId;
    installing = true;
    statusIsError = false;
    statusMessage = "正在打开安装程序…";

    try {
      await launchAppUpdateInstaller(stagingId);
      installerLaunched = true;
      statusMessage = "安装程序已启动。请按向导继续；开始安装前应用会自动退出。";
    } catch (error) {
      statusIsError = true;
      statusMessage = normalizeError(error);
    } finally {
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
    <button type="button" on:click={check} disabled={checking || downloading || installing || installerLaunched}>
      {checking ? "检查中…" : "检查更新"}
    </button>
    {#if availableUpdate}
      {#if downloaded}
        <button type="button" on:click={install} disabled={installing || checking || downloading}>
          {installing ? "正在打开安装程序…" : installerLaunched ? "重新打开安装程序" : "安装"}
        </button>
      {:else}
        <button type="button" on:click={download} disabled={downloading || checking || installing}>
          {downloading ? "下载中…" : "下载更新"}
        </button>
      {/if}
    {/if}
  </div>
  {#if statusMessage}
    <p class={statusIsError ? "error" : "status"} aria-live="polite">{statusMessage}</p>
  {/if}
</section>
