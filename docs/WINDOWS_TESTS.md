# Windows test checklist

Work through this in order: the first two parts decide whether the rest is worth testing. If something goes wrong, note its number and carry on. [Reporting](#reporting) says what to send.

## 1. Build and install

1. Quit Dock if it is running. If `%APPDATA%\com.gourav.dock\dock\settings.json` exists, copy it to your Desktop, so you can go back to it.
2. If an older version called "dock" is installed, uninstall it. Don't tick the box that deletes app data.
3. In PowerShell, in the project folder:

   ```powershell
   git fetch origin claude/laughing-allen-jpp5tv
   git checkout claude/laughing-allen-jpp5tv
   git pull
   pnpm install
   pnpm tauri build --config src-tauri/tauri.unsigned.json
   ```

4. Run the `Dock Studio_…-setup.exe` in `src-tauri\target\release\bundle\nsis`. SmartScreen may warn, because the installer has no certificate: choose **More info → Run anyway**.

- [ ] **1.1** The build finishes and the installer runs.
- [ ] **1.2** Dock Studio starts, and the dock appears.
- [ ] **1.3** If you had settings before, your shortcuts and theme are still there.

## 2. Dock, tray and startup

- [ ] **2.1** Clicking a dock icon opens its app.
- [ ] **2.2** Hovering over the dock is smooth on a bright and on a dark wallpaper.
- [ ] **2.3** Clicking the empty area just above the dock reaches the window or desktop behind it.
- [ ] **2.4** Clicking the tray icon opens Settings. The first time you close Settings, a message explains the tray. The second time there is no message.
- [ ] **2.5** Turn the calendar and search widgets off and on under **Widgets**. They disappear and come back, and nothing freezes.
- [ ] **2.6** Starting Dock Studio again from the Start menu does not add a second dock.
- [ ] **2.7** Turn on **Dock & Apps → Auto-hide Windows taskbar**, then quit from the tray menu. The normal taskbar comes back.
- [ ] **2.8** Turn on **System → Launch on login** and restart Windows. The dock appears once, Settings stays closed and your settings are kept.
- [ ] **2.9** Open and close an app that is not pinned. It appears in the dock and leaves it within a few seconds, also after locking and unlocking the PC.
- [ ] **2.10** Pointing at such an app shows its current window title, for example after switching browser tabs. Clicking it switches to that window.
- [ ] **2.11** With a second monitor: unplug it and plug it back in. The dock stays on a visible screen.

## 3. Launcher

Press `Alt+Space` to open it.

- [ ] **3.1** It opens and closes with `Alt+Space`, and typing goes straight into it. The magnifying glass on the dock does the same, also when the launcher is already open.
- [ ] **3.2** An app's name and `Enter` opens the app. `Ctrl+Enter` opens it as administrator.
- [ ] **3.3** `= 2*(3+4)` shows 14, and `yt lofi` searches YouTube.
- [ ] **3.4** Part of an open window's title switches to that window, also when it is minimised.
- [ ] **3.5** `lock` locks the PC. `restart` asks for a second `Enter`; press `Esc` instead.
- [ ] **3.6** `add` and an app's name pins it to the dock.
- [ ] **3.7** Open it over a full-screen video or game, and while an app running as administrator is in front. Note what happens.

## 4. File search

- [ ] **4.1** Part of the name of a file in Documents lists it. `Enter` opens it and `Shift+Enter` shows it in Explorer.
- [ ] **4.2** If OneDrive keeps your Desktop or Documents, files there are found too.
- [ ] **4.3** A file you just made is found after closing and opening the launcher.
- [ ] **4.4** Optional: with [Everything](https://www.voidtools.com/) running, **Settings → System** says so, and a file outside your folders is found.

## 5. Clipboard history, snippets and aliases

Turn on **System → Clipboard history** first.

- [ ] **5.1** Copy three texts, press `Ctrl+Shift+V` and paste an older one into Notepad, a browser and a chat app. The right text arrives each time, once.
- [ ] **5.2** Choose one with `Alt+2`. It pastes the same way.
- [ ] **5.3** Copy a **test entry** from your password manager. It is not in the list.
- [ ] **5.4** Restart Dock Studio. The list is still there.
- [ ] **5.5** Turn clipboard history off and on. The list is empty.
- [ ] **5.6** Add a snippet with two lines under **System → Snippets**. Its keyword and `Enter` pastes both lines.
- [ ] **5.7** Add an alias under **System → App aliases**. Typing it puts that app at the top.

## 6. Extensions

- [ ] **6.1** Make the dice example from [EXTENSIONS.md](EXTENSIONS.md). It appears in Settings, and `dice 20` works after you turn it on.
- [ ] **6.2** Replace its `main.js` with the line below and open the launcher again. `dice 1` says "It took too long" after about a second, and the launcher still works.

  ```js
  function search() { for (;;); }
  ```

## 7. Settings and appearance

- [ ] **7.1** Each preset under **Themes & Wallpaper** looks right, and text is easy to read.
- [ ] **7.2** **System → Backup & restore**: export, change something, import. The change is undone.
- [ ] **7.3** **About → Copy diagnostics** copies a report without your name or file paths. **Open logs folder** opens the folder.

## 8. Memory

Leave the PC alone for a minute after starting Dock Studio, then run this in PowerShell. Do it once with only the dock on, and once with all widgets on.

```powershell
$p = Get-CimInstance Win32_Process | Where-Object {
  $_.Name -eq 'dock.exe' -or
  ($_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -match 'com\.gourav\.dock|webview-exe-name=dock\.exe')
}
$p | Group-Object Name | Select-Object Name, Count
'Working set: {0:N0} MB' -f (($p | Measure-Object WorkingSetSize -Sum).Sum / 1MB)
'Private: {0:N0} MB' -f (($p | Measure-Object PrivatePageCount -Sum).Sum / 1MB)
```

| | `dock.exe` | `msedgewebview2.exe` | Working set | Private |
| --- | --- | --- | --- | --- |
| Before, all widgets on ([PERF_LOG.md](PERF_LOG.md)) | 1 | 9 | 632 MB | 273 MB |
| Dock only | | | | |
| All widgets on | | | | |

## 9. Browser options

Every window of Dock Studio is a WebView2 page. This restarts Dock Studio with different WebView2 options and measures each one. It takes about 20 minutes, moves the mouse pointer by itself, and changes none of your settings.

1. Turn on all widgets, close the Settings window, and minimise or close other windows. Plug in a laptop.
2. In PowerShell, in the project folder:

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts\measure-webview.ps1
   ```

3. Leave the PC alone until it prints a table. Dock Studio then starts normally again.

- [ ] **9.1** The table is complete. Copy it into your report, also if the **Note** column says that an option was not applied or did not start.

| Option | What it tries | What it could cost |
| --- | --- | --- |
| `default` | Today's options | |
| `no-spare` | No spare page process kept ready | Windows may open slower |
| `one-renderer` | All windows share one page process | One stuck page stops the others, and extensions are less separated |
| `gpu-inside` | Drawing happens in the browser process | A graphics driver crash closes every window |
| `no-gpu` | Drawing without the graphics card | More CPU and a less smooth dock |
| `small-heap` | Less memory for short-lived data | More CPU |

An option is only worth using if, in every run, private memory is at least 10% below `default` and CPU use is not higher. Microsoft advises against such options in released apps because they can change at any time, so in doubt `default` stays. An option that passes also needs parts 2, 3 and 7 checked again before it goes into the app.

## 10. Reinstall and uninstall

Do this last.

- [ ] **10.1** Run the installer again while Dock Studio is running. It closes and updates without an error, and your settings are kept.
- [ ] **10.2** Uninstall it without ticking the box that deletes app data. The shortcuts are gone, the taskbar is normal, and nothing starts at the next sign-in.
- [ ] **10.3** Install it again. Your settings are back.

## Reporting

For each problem, note:

- its number, and what happened instead
- your Windows version (press `Win+R` and run `winver`)
- the text from **About → Copy diagnostics**. If Dock Studio doesn't start, use the newest file in `%APPDATA%\com.gourav.dock\logs`

Also send the memory table and the browser options table. Leave out passwords, clipboard contents and the private key `dock.key`.
