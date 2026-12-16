import { invoke } from "@tauri-apps/api/core";
import type { UpdateInfo } from "../types/update";
import { isTauriRuntime } from "./tauriRuntime";

export async function checkForUpdates(): Promise<UpdateInfo> {
  if (!isTauriRuntime()) {
    throw new Error("检查更新仅在桌面应用中可用");
  }

  return invoke<UpdateInfo>("check_for_updates");
}
