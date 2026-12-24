# Playtime Farmer

A tiny Windows tray utility that keeps a Discord-detectable game "running" so the desktop client counts playtime toward Discord's **Game Time** badge (and **Game Variety** when you switch titles) while you are not actually playing.

- Tray app + carrier process: about **20 MB RAM total**; executable is about **370 KB**.
- No Discord files, tokens, API calls, client mods or DLL injection. It only runs a local process with a game executable name and an off-screen titled window; Discord's own game detection does the rest.
- 94 built-in games in five submenus, including ARK: Survival Evolved/Ascended, Rust, Counter-Strike 2, Apex Legends, Elden Ring, GTA V, Roblox, League of Legends, WoW, plus 23 Steam 18+ titles.

## Reality check

This fools Discord's client into thinking a game is running; it is still activity spoofing. Discord's Terms of Service prohibit tampering with its telemetry, and badges or accounts can be removed or actioned. There is **no guarantee** of avoiding a flag or ban. The design deliberately touches nothing belonging to Discord, but use it at your own risk and avoid absurd 24/7 uptime on an account you cannot afford to lose.

Also note: the activity badges are an experiment on Discord's side. Your account must have them rolled out, and progress can take a while to appear.

## Requirements

- Windows 10/11 x64.
- Discord desktop running and logged in.
- In Discord: **User Settings → Data & Privacy → Use data to personalize my Discord experience** = ON.
- In Discord: **User Settings → Activity Privacy** (game activity detection) = ON.
- Only the desktop app counts; mobile/console do not.

## Run

Launch `dist\PlaytimeFarmer.exe`. It shows a new icon in the system tray overflow (`^`), starts farming Overwatch immediately, and keeps a session timer.

Click or right-click the tray icon:

| Item | Action |
| --- | --- |
| Status / Session playtime | Live state and time farmed since the tray app started |
| Pause farming / Resume farming | Stops or restarts the carrier; saved in the config |
| Game → Popular / Survival & Shooters / Indie & Co-op / Strategy & Sim / 18+ (Steam) | Switch the game being mimicked. The current game is ticked and its category says `(current)`. Switching also works toward Game Variety. |
| Start with Windows | Toggles an `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry pointing at the current exe path |
| Open config folder | Opens `%APPDATA%\PlaytimeFarmer` in Explorer |
| Quit Playtime Farmer | Stops the carrier and removes its copied files |

Discord should show **Playing &lt;game&gt;** in the member/activity area (and open its overlay hook point) within a few seconds. If nothing appears, wait up to ~15 seconds or restart Discord once.

### Built-in games

All 94 entries use executable entries copied verbatim from Discord's detectable-applications list (win32, non-launcher), checked on 2026-12-24.

- **Popular (18):** Overwatch, Grand Theft Auto V Legacy, ELDEN RING, Baldur's Gate III, Cyberpunk 2077, The Witcher 3: Wild Hunt, Red Dead Redemption 2, Skyrim Special Edition, Fallout 4, ROBLOX, League of Legends, World of Warcraft, Marvel Rivals, VALORANT, Diablo IV, Destiny 2, Warframe, Rainbow Six Siege.
- **Survival & Shooters (22):** ARK: Survival Evolved, ARK: Survival Ascended, Rust, Counter-Strike 2, Apex Legends, PUBG: BATTLEGROUNDS, DayZ, Escape from Tarkov, HELLDIVERS 2, Palworld, Valheim, The Forest, Sons of the Forest, 7 Days to Die, Unturned, Satisfactory, Subnautica, No Man's Sky, Sea of Thieves, VRChat, Phasmophobia, Project Zomboid.
- **Indie & Co-op (21):** Celeste, Hades, Cuphead, Hollow Knight, Terraria, Stardew Valley, Vampire Survivors, Slay the Spire, Dead Cells, UNDERTALE, Portal 2, The Binding of Isaac: Rebirth, Lethal Company, Content Warning, R.E.P.O., Schedule I, Among Us, Overcooked! 2, It Takes Two, Balatro, Doki Doki Literature Club!.
- **Strategy & Sim (10):** Factorio, RimWorld, Kerbal Space Program, Cities: Skylines, Cities: Skylines II, Sid Meier's Civilization VI, Hearts of Iron IV, Europa Universalis IV, Crusader Kings III, Age of Empires IV.
- **18+ (Steam) (23):** HuniePop, HuniePop 2: Double Date, HunieCam Studio, House Party, Mirror, Booty Calls, FreshWomen, Subverse, OnlyCans: Thirst Date, DEEP SPACE WAIFU, LEWDAPOCALYPSE Hentai Evil, Hentai vs. Furries, Hooked on You, Dream Daddy, Being a DIK, Treasure of Nadia, Acting Lessons, College Kings, FlipWitch, Crush Crush, Booty Farm, Waifu Shop, Doki Doki Literature Club Plus!.

Some entries are plain names (`overwatch.exe`, `shootergame.exe`, `rustclient.exe`); others are relative paths (`win64/cs2.exe`, `game/eldenring.exe`, `waifu shop/waifu shop.exe`). The carrier recreates those folders under its own directory and runs the process from the matching path, which is what Discord's path-suffix matching expects.

## Custom games

Built-ins are chosen from Discord's detectable list, but you can add any other entry from that list yourself:

1. Quit the tray app.
2. Open `%APPDATA%\PlaytimeFarmer\config.ini` (or use **Open config folder**).
3. Edit:

   ```ini
   name=My Game
   exe=game/eldenring.exe
   title=My Game
   paused=0
   ```

   - `exe` must be a relative executable entry from `https://discord.com/api/v10/applications/detectable` (win32, `is_launcher: false`). For example `celeste.exe`, `bin/bg3.exe`, `win64/valorant-win64-shipping.exe`.
   - Folders are allowed with `/` or `\`; absolute paths, drive letters, `..`, and non-`.exe` names are rejected and fall back to Overwatch.
   - If the entry is in the built-in list, `name`/`title` can be omitted; otherwise `name` and `title` default to the exe stem.
4. Start `PlaytimeFarmer.exe` again.

Changing the exe while the app is running is not picked up until restart.

## Files and uninstall

| Path | Purpose |
| --- | --- |
| `%APPDATA%\PlaytimeFarmer\config.ini` | Selected game and paused state |
| `%APPDATA%\PlaytimeFarmer\farmer.log` | Small start/stop/error log (Unix timestamps) |
| `%LOCALAPPDATA%\PlaytimeFarmer\carrier\...` | Temporary copy of the exe under the game's relative path; removed on pause/switch/quit |

Uninstall: quit from the tray menu (or kill `PlaytimeFarmer.exe`), disable **Start with Windows** first if you enabled it, then delete `dist\PlaytimeFarmer.exe`, `%APPDATA%\PlaytimeFarmer`, and `%LOCALAPPDATA%\PlaytimeFarmer`.

## How it works

1. The tray app validates the selected relative exe path and copies its own executable to `%LOCALAPPDATA%\PlaytimeFarmer\carrier\<exe path>`.
2. It spawns that copy with `--carrier <tray pid> <window title>`. The carrier is a GUI-subsystem process that creates one off-screen, minimised, titled top-level window and idles in a message loop.
3. Discord's desktop client sees the process name/path and window, matches it against its detectable-games cache, and reports the game as playing.
4. A 2-second watchdog restarts the carrier if it exits. The carrier checks its parent PID every 2 seconds and exits by itself if the tray app was killed.
5. Pausing/stopping kills the carrier, removes the copied file, banks elapsed time into the session counter, and saves config. External writes to Discord, network calls, and persistence beyond the optional Run key do not exist.

## Build

Requires Rust (stable, `x86_64-pc-windows-msvc`), MSVC build tools, and the Windows SDK (for `rc.exe`). The icon is embedded as resource ID 1.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File build.ps1
```

`build.ps1` regenerates `assets\icon.ico` if missing, builds release, and copies the result to `dist\PlaytimeFarmer.exe`. To regenerate the icon alone:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\make-icon.ps1
```

Manual build:

```powershell
cargo build --release --offline   # or omit --offline to let Cargo fetch windows-sys 0.52
```

Project layout: `src/main.rs` (tray, config, menu, watchdog), `src/carrier.rs` (carrier process), `src/games.rs` (94 validated built-ins), `build.rs` (resource compilation).

## License

MIT — see [LICENSE](LICENSE).

Not affiliated with or endorsed by Discord Inc.
