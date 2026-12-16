import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "./tauriRuntime";

export async function openReleasePage(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    throw new Error("打开下载页仅在桌面应用中可用");
  }

  await invoke("open_release_page", { url });
}
