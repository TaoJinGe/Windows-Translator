import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "./tauriRuntime";

export async function getAppVersion(): Promise<string> {
  if (!isTauriRuntime()) {
    return "";
  }

  return invoke<string>("get_app_version");
}
