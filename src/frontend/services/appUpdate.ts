import { getVersion } from "@tauri-apps/api/app";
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

export async function installAppUpdate(
  update: Update,
  onProgress: (event: DownloadEvent) => void
): Promise<void> {
  if (!isTauriRuntime()) {
    throw new Error("安装更新仅在桌面应用中可用");
  }

  await update.downloadAndInstall(onProgress);
}

export async function closeAppUpdate(update: Update): Promise<void> {
  await update.close();
}
