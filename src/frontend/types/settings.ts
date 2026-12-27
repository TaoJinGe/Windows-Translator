export interface AppSettings {
  settingsVersion: number;
  apiBaseUrl: string;
  apiKey: string;
  model: string;
  sourceLang: string;
  targetLang: string;
  defaultLanguagePair: string;
  hotkey: string;
  translateHotkey: string;
  clearHotkey: string;
  alwaysOnTop: boolean;
  streamOutput: boolean;
  launchAtStartup: boolean;
  silentStartup: boolean;
  showMainWindowOnManualLaunch: boolean;
  rememberWindowPosition: boolean;
  windowPositionX: number | null;
  windowPositionY: number | null;
  rememberWindowSize: boolean;
  windowWidth: number | null;
  windowHeight: number | null;
  closeAction: "tray" | "minimize";
}

export const defaultSettings: AppSettings = {
  settingsVersion: 4,
  apiBaseUrl: "https://api.openai.com/v1",
  apiKey: "",
  model: "gpt-4o-mini",
  sourceLang: "auto",
  targetLang: "auto",
  defaultLanguagePair: "zh-CN|en",
  hotkey: "Ctrl+Alt+T",
  translateHotkey: "Ctrl+Enter",
  clearHotkey: "Ctrl+Backspace",
  alwaysOnTop: false,
  streamOutput: false,
  launchAtStartup: false,
  silentStartup: false,
  showMainWindowOnManualLaunch: false,
  rememberWindowPosition: false,
  windowPositionX: null,
  windowPositionY: null,
  rememberWindowSize: false,
  windowWidth: null,
  windowHeight: null,
  closeAction: "tray"
};
