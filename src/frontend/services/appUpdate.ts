import { getVersion } from "@tauri-apps/api/app";
import { Channel, invoke } from "@tauri-apps/api/core";
import {
  check,
  type DownloadEvent,
  type Update
} from "@tauri-apps/plugin-updater";
import { isTauriRuntime } from "./tauriRuntime";

export type AppUpdate = Update;
export type AppUpdateProgress = DownloadEvent;

export async function getAppVersion(): Promise<string> {
  if (!isTauriRuntime()) {
    return "";
  }

  return getVersion();
}

export async function checkAppUpdate(): Promise<Update | null> {
  if (!isTauriRuntime()) {
    throw new Error("检查更新仅在桌面应用中可用");
  }

  return check({ timeout: 15000 });
}

export async function downloadAppUpdate(
  update: Update,
  onProgress: (event: DownloadEvent) => void
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("下载更新仅在桌面应用中可用");
  }

  const channel = new Channel<DownloadEvent>();
  channel.onmessage = onProgress;

  return invoke<string>("prepare_update_installer", {
    updateRid: update.rid,
    onEvent: channel
  });
}

export async function launchAppUpdateInstaller(stagingId: string): Promise<void> {
  if (!isTauriRuntime()) {
    throw new Error("安装更新仅在桌面应用中可用");
  }

  await invoke("launch_update_installer", { stagingId });
}

export async function discardAppUpdateInstaller(stagingId: string): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }

  await invoke("discard_update_installer", { stagingId });
}

export async function closeAppUpdate(update: Update): Promise<void> {
  await update.close();
}
