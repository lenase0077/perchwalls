<p align="center">
  <img src="assets/icon-256.png" width="80" alt="PerchWalls icon">
</p>

<h1 align="center">PerchWalls</h1>

<p align="center">
  Lightweight daily wallpaper picker add-on for <a href="https://github.com/gelenmedya/rustyfiles">rustyfiles</a>.<br>
  Wallpaper module adapted from <a href="https://github.com/Rover1218/PixelPerch">PixelPerch</a> (MIT, by Rover1218).
</p>

![PerchWalls following rustyfiles' theme and Mica material](assets/screenshot.png)

## Features

- **9 curated sections:** Calm, Anime, Ghibli, Nature, Space, City, Minimal, Today (Bing), and Photos (Unsplash via Picsum).
- **Privacy-first networking:** Only contacts `bing.com`, `wallhaven.cc` (SFW filter), and `picsum.photos` when browsing or refreshing. No cookies, no web cache, no accounts, no telemetry.
- **One-click backup ("Your wallpaper"):** Automatically copies your existing desktop wallpaper before changing it so you can restore it anytime.
- **Daily mode (opt-in background task):** Toggle **Daily** on any section to apply the day's first wallpaper automatically and register a limited-privilege (`PerchWallsDaily`) Windows Scheduled Task that runs `perchwalls.exe --daily` silently once a day with no window or console. Toggling it off or running `--uninstall` removes the task cleanly.
- **Follows rustyfiles' look:** Reads and watches `look.json` (theme, colors, accent, font, text size, language, and window material) live. Supports **HyperGlass** (`rf-glass`) with automatic fallback to Mica, Mica Alt, Acrylic, or Solid.
- **Clean uninstall:** Accepts `--uninstall`, removes the `PerchWallsDaily` scheduled task if enabled, and exits `0`. Writes no Run keys or shell hooks.

## Attribution

- Wallpaper sourcing, caching, aspect-ratio cropping, "Your wallpaper" backup/restore, and dominant-color accent extraction are adapted from **PixelPerch** by [Rover1218](https://github.com/Rover1218/PixelPerch) (MIT).
- HyperGlass rendering uses `rf-glass` from **rustyfiles** by [gelenmedya](https://github.com/gelenmedya/rustyfiles) (MIT).

## Data Storage

Settings and cached images are stored in `%APPDATA%\PerchWalls`, outside the add-on installation folder so updates never wipe them.

## CLI Arguments

- `--theme <system|light|dark|black>`
- `--lang <code>` (13 languages: `en`, `es`, `pt-BR`, `de`, `fr`, `tr`, `ru`, `ja`, `ko`, `vi`, `hi`, `zh-Hans`, `zh-Hant`; defaults to `en`)
- `--daily` (silent headless daily check used by the opt-in scheduled task)
- `--uninstall`
- Unknown arguments are ignored silently per rustyfiles' add-on contract.

## Build from Source

```powershell
cargo test
cargo build --release --locked
```

## Testing Locally in rustyfiles

```powershell
$env:RUSTYFILES_ADDONS_MANIFEST = "D:\Otros Repos\Rustyextension\addons.local.json"
$env:RUSTYFILES_CONFIG_DIR = "$env:TEMP\rustyfiles-addon-test"
$env:RUSTYFILES_MULTI_INSTANCE = "1"
& "$env:LOCALAPPDATA\rustyfiles\rustyfiles.exe"
```

## License

MIT — see [LICENSE](LICENSE).
