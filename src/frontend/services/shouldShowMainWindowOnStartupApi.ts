import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "./tauriRuntime";

export async function shouldShowMainWindowOnStartup(): Promise<boolean> {
  if (!isTauriRuntime()) {
    return true;
  }

  return invoke<boolean>("should_show_main_window_on_startup");
}
