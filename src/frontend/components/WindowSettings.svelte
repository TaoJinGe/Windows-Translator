<script lang="ts">
  import type { AppSettings } from "../types/settings";

  export let form: AppSettings;

  function handleSilentStartupChange(event: Event): void {
    if ((event.currentTarget as HTMLInputElement).checked) {
      form.launchAtStartup = true;
    }
  }
</script>

<h2>窗口</h2>
<label>
  关闭按钮
  <select bind:value={form.closeAction}>
    <option value="tray">隐藏到托盘</option>
    <option value="minimize">最小化到任务栏</option>
  </select>
</label>
<label class="check"><input type="checkbox" bind:checked={form.alwaysOnTop} /> 窗口置顶</label>
<label class="check"><input type="checkbox" bind:checked={form.streamOutput} /> 流式输出</label>
<label class="check"><input type="checkbox" bind:checked={form.launchAtStartup} disabled={form.silentStartup} /> 开机自启动</label>
<label class="check">
  <input type="checkbox" bind:checked={form.silentStartup} on:change={handleSilentStartupChange} />
  静默启动
</label>
<p class="setting-hint">开启后自动启用开机自启；开机时只在右下角托盘显示图标，保存后下次启动生效。</p>
<label class="check setting-subcheck">
  <input type="checkbox" bind:checked={form.showMainWindowOnManualLaunch} disabled={!form.silentStartup} />
  手动启动时直接打开主界面
</label>
<p class="setting-hint">开启静默启动后，未勾选此项时手动启动也只显示托盘图标；开机启动始终不显示主界面。</p>
<label class="check"><input type="checkbox" bind:checked={form.rememberWindowPosition} /> 上次关闭位置打开</label>
