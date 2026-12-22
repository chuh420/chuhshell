# chuhshell

a Wayland desktop shell for Hyprland, niri and sway, written in Rust. it draws the bar, panels, notifications, OSD and wallpaper of a material desktop in one process, with no Qt, GTK or GPU stack.

![control center](docs/screenshots/control.webp)

on one 1920x1080 output it idles at about 32 MB RSS and under 0.1% CPU.

## status

chuhshell is in beta. I built it for my own desktop and then moved every personal path and tool into a config file. expect bugs.

- Hyprland is my daily driver and the best tested.
- niri and sway were only checked in a nested session: the shell starts, picks the compositor, draws the bar and follows workspaces. I have not used them for real work.
- I tested the NetworkManager backend against real NetworkManager 1.58 on virtual radios (see [development](#development)): open, WPA2, WPA3, mixed WPA2/WPA3 and hidden networks, wrong passwords, daemon restarts. I have not used it on real hardware yet.

## features

- **bar**: workspaces, the playing track, clock, CPU and RAM, keyboard layout, Wi-Fi, VPN, Bluetooth, volume, battery and tray, split into groups. each style draws its own bar. it sits on any screen edge: pick one in the themes panel, and each style keeps its own.
- **control center**: CPU, RAM and battery rings, network and Bluetooth tiles, switches for keep awake, do not disturb, the microphone and wallpaper colors, volume and brightness sliders, a media card, shortcuts to notifications, clipboard, screenshots, wallpapers, lock and the power menu.
- **media**: any MPRIS player shows up in the bar and the control center with cover art, play, pause, next and previous.
- **launcher**: Unicode search over desktop entries, pinned and hidden apps, terminal entries in your terminal, every app in its own `app.slice` scope.
- **notifications**: a full `org.freedesktop.Notifications` server with actions, images, markup, history and do not disturb.
- **tray**: StatusNotifierItem host with dbusmenu submenus.
- **Wi-Fi and Bluetooth**: iwd or NetworkManager, and BlueZ, with scan, connect, forget, a password agent and pairing prompts.
- **VPN**: Proton VPN through its `protonvpn` CLI: connect to the fastest or a chosen country, favorites, recent countries, traffic and the NetShield, kill switch and accelerator settings.
- **audio**: PipeWire output and input with device selection.
- **battery**: UPower details, level and power history, power profiles.
- **clipboard**: cliphist history with image thumbnails.
- **wallpapers**: a gallery with search, live wallpapers through mpvpaper, a circle reveal on apply and an optional palette from the wallpaper through matugen.
- **styles**: `ink`, `plain` and `pixel` change the whole shell, from the bar to the motion, and carry over to Hyprland and kitty. see [styles](#styles).
- **themes**: a panel with style chips, the palettes of the current style (19 in total), wallpaper colors and their matugen scheme, per-color overrides, and app color files rendered from your matugen templates for static palettes too.
- **cursors**: a cursor theme picker in the themes panel that can recolor themes to the current palette.
- **calendar**, **power menu** and a **system** panel with cores, temperatures, disk, load and top processes.

## styles

pick a style in the themes panel, with `chuhshell msg theme style NAME` or with `theme.style` in the config.

![bars of plain and pixel](docs/screenshots/bars.webp)

### ink

the default, and the one in the [screenshots](#screenshots) below. rounded cards, soft shadows, kanji numerals for workspaces and Japanese words next to panel titles and weekdays. panels grow out of their bar chip, content cascades in and clicks send a ripple from the pointer, on the Material 3 expressive curves. the kanji come from an embedded font, so you need no CJK font.

palettes: gruvbox, ember, lavender, glacier, catppuccin-mocha, nord, tokyo-night, rose-pine, everforest.

### plain

monochrome and square. JetBrains Mono for all text, hairlines in place of cards, outlined buttons that invert when selected, thin sliders. red marks what is dangerous or low. a panel opens as a line drawn from its bar chip that unrolls downward, and nothing bounces. on Hyprland, windows unroll from a line and fold back into one.

![plain in the graphite and paper palettes](docs/screenshots/plain.webp)

palettes: graphite, paper (light), sepia, slate, moss.

### pixel

a glitching terminal in Departure Mono, with no antialiasing. the bar is a row of readouts, the control center has segmented meters, and panel frames have slices knocked out of place with shards falling off. panels, notifications and the OSD arrive and leave through band shifts, RGB split and scanlines. on Hyprland, the windows of a workspace you leave break apart over the next one, a closed window breaks apart in place, and a new one shows through the pieces of what was there.

![pixel in the redline palette, settled and opening](docs/screenshots/pixel.webp)

palettes: redline, acid, netrunner, synth, amber.

### what a style remembers

each style keeps its last palette, color mode, matugen scheme, wallpaper and cursor. switch away and back, and you get them as you left them.

in Hyprland, `pixel` leaves afterimages of the cursor behind fast mouse movement, in three colors of the palette. they stay away from fullscreen windows. the "animation" switch in the themes panel turns them off. the style file carries `cursor_stretch = false` for `pixel`, so your config can switch off a cursor plugin such as hypr-dynamic-cursors while the trail is on.

a style also sets window rounding, gaps, borders, shadows, blur and animations in Hyprland, and the font, cursor, padding and tabs in kitty. `ink` leaves your kitty settings and Hyprland animations alone. both need two lines in your configs, see [style files](#style-files).

## screenshots

<table>
  <tr>
    <td><img src="docs/screenshots/launcher.webp" alt="launcher"></td>
    <td><img src="docs/screenshots/wallpapers.webp" alt="wallpapers"></td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/themes.webp" alt="themes"></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/calendar.webp" alt="calendar"></td>
    <td><img src="docs/screenshots/battery.webp" alt="battery"></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/audio.webp" alt="sound"></td>
    <td><img src="docs/screenshots/system.webp" alt="system"></td>
  </tr>
</table>

## supported systems

| | supported | picked by |
| --- | --- | --- |
| compositor | Hyprland, niri, sway | `HYPRLAND_INSTANCE_SIGNATURE`, `NIRI_SOCKET` or `SWAYSOCK` |
| Wi-Fi | iwd, NetworkManager (open, WEP, WPA2, WPA3, OWE, saved enterprise profiles) | the service that owns its name on the system bus; NetworkManager wins when both run |

Hyprland shows a fixed number of workspaces plus any busy ones above it. niri and sway show their real workspace list. under another compositor the bar runs without workspaces.

chuhshell hides a chip or panel when its service is missing: no UPower battery, no BlueZ adapter, no Wi-Fi service, no backlight or `brightnessctl`, no `cliphist`, no power-profiles-daemon, no matugen, no `protonvpn`. each missing tool gets one line in the log.

## requirements

to build:

- Rust 1.99 or newer
- PipeWire headers and clang (for the `pipewire` crate bindings)
- libxkbcommon
- network access for the first build: cargo fetches the toolkit, [chuhui](https://github.com/chuh420/chuhui), from GitHub

to run:

- Hyprland, niri or sway
- fonts: Adwaita Sans and JetBrainsMono Nerd Font, plus JetBrains Mono for `plain` (or set your own in the config). the pixel fonts are embedded
- PipeWire with WirePlumber (`wpctl`)

optional, each one turns on a feature:

| tool | feature |
| --- | --- |
| UPower, power-profiles-daemon | battery chip and panel, power profiles |
| iwd or NetworkManager, `ip`, `rfkill` | Wi-Fi panel, airplane mode |
| BlueZ | Bluetooth panel |
| `brightnessctl` | brightness slider and keys |
| `cliphist`, `wl-clipboard` | clipboard panel |
| ImageMagick, ffmpeg | wallpaper previews, posters for live wallpapers |
| mpvpaper | live wallpapers |
| matugen | colors from the wallpaper |
| hyprlock or swaylock | lock (otherwise `loginctl lock-session`) |
| grim, slurp, `wl-copy` | the default screenshot command |
| pavucontrol | the default mixer |
| `systemd-run` | apps in their own scopes |

suspend, reboot and power off go through logind.

## install

on Arch, install from the AUR: `chuhshell` builds the latest release, `chuhshell-git` builds `main`.

```sh
paru -S chuhshell
```

the package installs the binary to `/usr/bin` and the unit to `/usr/lib/systemd/user`. the PKGBUILDs live in `dist/aur`. every [release](https://github.com/chuh420/chuhshell/releases) also has a prebuilt x86_64 binary with the unit and licenses. by hand:

```sh
cargo build --release
install -Dm755 target/release/chuhshell ~/.local/bin/chuhshell
install -Dm644 dist/chuhshell.service ~/.config/systemd/user/chuhshell.service
systemctl --user daemon-reload
systemctl --user start chuhshell.service
```

the unit starts after `graphical-session.target` and stops with it. it conflicts with `swaync`, because both claim the notification D-Bus name. add conflicts for your own units in a drop-in under `~/.config/systemd/user/chuhshell.service.d/`. start the unit from your compositor config or session script. logs go to `journalctl --user -u chuhshell.service`; set `CHUHSHELL_LOG=debug` for more.

turn off compositor animations for the `material-*` layer namespaces. the shell animates its own surfaces.

## config

the shell reads `~/.config/chuhshell/config.toml` (`$XDG_CONFIG_HOME` is respected). every key is optional, and a missing file means defaults. save the file and the shell picks up the change. when the file has an error, the shell keeps the last working settings and shows a notification.

```sh
chuhshell config default   # print a config with every key
chuhshell config check     # validate your file
chuhshell config path      # print where the shell looks
```

```toml
[general]
scale = 1.22                       # ui scale, 0.5 to 4
corners = 0.35                     # corner rounding over the style's value, 0 (radii shrink to the style's floor) to 1 (full radius)
terminal = "foot"                  # default: $TERMINAL, xdg-terminal-exec, then kitty, foot, alacritty, wezterm, ghostty
clock_format = "%a, %-d %b  ·  %H:%M"
wallpapers_dir = "~/Pictures/Wallpapers"   # default: XDG_PICTURES_DIR/Wallpapers

[fonts]                            # the style picks fonts; keys set here win in every style
ui = "Adwaita Sans"
icons = "JetBrainsMono Nerd Font Mono"
icon_fallback = "JetBrainsMonoNL Nerd Font"

[bar]
workspaces = 5                     # fixed slots on Hyprland

[launcher]
pinned = ["kitty", "firefox"]      # matched against desktop file ids, shown first

[keyboard.labels]
"English (US)" = "US"              # layout name fragment = label

[theme]
name = "graphite"                  # a palette of the style below; see styles for the names
style = "plain"                    # ink, plain, pixel
auto = false                       # colors from the wallpaper through matugen
scheme = "tonal-spot"              # tonal-spot, content, fidelity, vibrant, rainbow, neutral
templates = "~/.config/matugen/templates"

[theme.colors]
green = "#a3be8c"                  # override any of bg, dim, surface, elevated, line, text, muted, green, yellow, red, blue

[commands]
lock = "hyprlock"
screenshot = 'grim -g "$(slurp)" - | wl-copy'
mixer = "pavucontrol"

[hooks]
wallpaper_changed = "~/bin/wallpaper-sync"   # $1 = shown image (a poster for videos), $2 = selected file
theme_changed = "~/bin/theme-reload"         # $1 = auto or static

[vpn]
home = "KZ"                        # your country, left out of "fastest"; default: from the time zone
exclude = ["RU"]                   # countries "fastest" skips
```

commands and hooks run through `sh -c`.

### files

| path | content |
| --- | --- |
| `~/.config/chuhshell/config.toml` | config |
| `~/.local/state/chuhshell/` | wallpaper, theme mode, what each style remembers, cursor, hidden and pinned apps, battery history, VPN favorites and recent countries |
| `~/.local/state/chuhshell/theme/` | matugen output in `auto/`, your static snapshots, and `current` linking to one of them |
| `~/.local/state/chuhshell/style/` | `hyprland.lua` and `kitty.conf` for the current style |
| `~/.local/share/fonts/chuhshell/` | Spleen 8x16, installed for the terminal when you pick `pixel` |
| `~/.cache/chuhshell/` | previews, posters, clipboard thumbnails |

in auto mode the shell renders its own color template plus every file in `theme.templates` into `theme/auto/`. for a static palette it fills the same templates with that palette's colors into `theme/<name>/`. a palette picked in the themes panel is remembered and wins over `theme.name` at startup. point your apps at `~/.local/state/chuhshell/theme/current/` and reload them from the `theme_changed` hook.

the palette in `theme.name` applies when it belongs to the current style. otherwise the style uses its own default: gruvbox, graphite or redline.

### style files

a style you pick is remembered and wins over `theme.style` at startup. the shell rewrites `style/hyprland.lua` and `style/kitty.conf` when their content changes and then runs the `theme_changed` hook, so reload both apps from it.

`hyprland.lua` returns a table. read it from your Hyprland Lua config and fall back to your own values:

| key | value |
| --- | --- |
| `rounding`, `gaps_in`, `gaps_out`, `border_size` | numbers |
| `shadow` | `enabled`, `range`, `sharp`, `color` |
| `blur` | boolean |
| `curves` | list of `name` and `spec` for `hl.curve`; missing in `ink` |
| `animations` | list of tables for `hl.animation`; missing in `ink` |

```lua
local ok, style = pcall(dofile, os.getenv("HOME") .. "/.local/state/chuhshell/style/hyprland.lua")
if not ok then style = {} end
hl.config({ general = { gaps_in = style.gaps_in or 6 }, decoration = { rounding = style.rounding or 14 } })
for _, curve in ipairs(style.curves or {}) do hl.curve(curve.name, curve.spec) end
for _, animation in ipairs(style.animations or {}) do hl.animation(animation) end
```

put the kitty file last in `kitty.conf`, so it can override your cursor and padding:

```
include ~/.local/state/chuhshell/style/kitty.conf
```

it is empty in `ink`. `pixel` sets the font to 16 px and makes the zoom keys step by whole cells, because a pixel font blurs between them.

## usage

running `chuhshell` with no arguments starts the shell. a second instance exits if one already answers.

`chuhshell msg COMMAND` talks to the running shell over `$XDG_RUNTIME_DIR/chuhshell.sock`, so key bindings can call it directly:

| command | action |
| --- | --- |
| `launcher`, `menu`, `calendar`, `wallpapers`, `themes`, `clipboard`, `power` | open a centered panel |
| `wifi`, `vpn`, `bluetooth`, `audio`, `battery`, `system`, `notifications` | open an anchored panel |
| `vpn toggle`, `vpn connect [COUNTRY]`, `vpn disconnect` | switch the VPN; `connect` without a country code picks the fastest |
| `vpn status` | print the VPN state as JSON |
| `close` | close the open panel |
| `awake`, `dnd` | toggle keep awake or do not disturb |
| `volumeUp`, `volumeDown`, `volumeMute`, `micMute` | change audio and show the OSD |
| `brightnessUp`, `brightnessDown` | change brightness and show the OSD |
| `lock`, `suspend`, `screenshot`, `mixer` | run the configured command or the logind call |
| `wallpaper [PATH]` | apply a wallpaper, or print the current one |
| `osd KIND TEXT` | show a custom OSD message |
| `tray ID` | open a tray item menu |
| `theme [auto\|static\|toggle]` | wallpaper colors on or off |
| `theme scheme [NAME\|next]` | pick the matugen scheme |
| `theme palette [NAME]` | pick a palette of the current style, or print the current one |
| `theme bar [top\|bottom\|left\|right\|next]` | move the bar to a screen edge, or print the current one |
| `theme style [NAME\|next]` | pick a style (`ink`, `plain`, `pixel`), or print the current one |
| `inspect` | print the shell state as JSON |

```lua
bind("SUPER + D", hl.dsp.exec_cmd("chuhshell msg launcher"))
bind("SUPER + Space", hl.dsp.exec_cmd("chuhshell msg menu"))
bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("chuhshell msg volumeUp"), { locked = true, repeating = true })
bind("Print", hl.dsp.exec_cmd("chuhshell msg screenshot"))
```

in the bar, a click on the track pauses or resumes the player and a right click skips to the next track. a right click on the volume chip mutes, on the bell it toggles do not disturb, on the VPN chip it connects or disconnects.

in the launcher, `Ctrl + P` or a right click pins the selected app to the top or unpins it, `Ctrl + H` hides it and `Ctrl + Shift + H` shows hidden ones. pinned apps carry a pin icon. the wallpaper gallery reads your wallpapers folder and its `live wallpapers` subfolder; cursor themes go in `cursors` inside it and are picked in the themes panel (`Tab` switches between wallpapers and themes). live wallpapers pause while the active workspace has windows or the screen is locked.

## how it works

| crate | role |
| --- | --- |
| `config` | XDG paths and the TOML config |
| `services` | compositors, PipeWire, UPower, iwd, NetworkManager, BlueZ, logind, notifications, tray, MPRIS players, apps, clipboard, wallpapers, themes, Proton VPN |
| `shell` | the binary: shell state, surfaces, panels and IPC |

Wayland surfaces, painting, text and widgets come from [chuhui](https://github.com/chuh420/chuhui), a CPU-rendered toolkit that started in this repository. `Cargo.toml` pins its commit.

calloop drives everything on one thread. zbus futures run on its executor, and each image decode or file scan runs on its own short-lived thread. the shell repaints only damaged regions after frame callbacks and frees surfaces you close.

## development

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

the tests include property tests for the parsers and a notification server test on a private D-Bus session bus, so you need `dbus-daemon`. GitHub Actions runs the same three commands in an Arch container on every push and pull request.

to look at a change without restarting your shell, render the bar and panels to PNG files with made-up data:

```sh
CHUHSHELL_PREVIEW_DIR=/tmp/preview cargo test -p shell dump -- --ignored
```

`CHUHSHELL_PREVIEW_PANELS=control,calendar` picks the panels and `CHUHSHELL_PREVIEW_UNTIL=200` stops the clock at 200 ms to catch a frame of the open animation. `CHUHSHELL_PREVIEW_STYLE=pixel` and `CHUHSHELL_PREVIEW_PALETTE=acid` pick the style and the palette.

to build against a local checkout of the toolkit, patch it for one command:

```sh
cargo build \
  --config 'patch."https://github.com/chuh420/chuhui".chuhui.path="../chuhui/crates/ui"' \
  --config 'patch."https://github.com/chuh420/chuhui".chuhui-platform.path="../chuhui/crates/platform"'
```

this rewrites `Cargo.lock`; restore it before you commit. after pushing the toolkit change, put its commit into both `rev` keys in `Cargo.toml`.

the kanji decor font is a subset of Noto Sans CJK JP in `crates/shell/assets/decor.otf`. after adding a word to `crates/shell/src/decor.rs`, rebuild the subset with `tools/decor-font`. it needs python-fonttools and reads `NotoSansCJK-Medium.ttc` from noto-fonts-cjk; pass another source font as the first argument. the script takes every non-ASCII character outside the tests in `decor.rs` and stops when the source font lacks one. add the new word to `all_text()` too, so `cargo test` checks the embedded font.

`tools/netlab` builds a Wi-Fi lab out of `mac80211_hwsim` radios: hostapd serves `lab-open`, `lab-wpa2`, `lab-sae`, `lab-mixed`, `lab-hidden` and `lab-hidden-open` in one network namespace, and NetworkManager or iwd runs in another with its own system bus. your own Wi-Fi keeps working, and only the user who started the lab can reach its bus. it needs root, `hostapd`, `dnsmasq`, `networkmanager` and `iwd`.

```sh
tools/netlab up nm    # or: tools/netlab up iwd
cargo test -p services --test network_lab -- --ignored --test-threads=1
tools/netlab down
```

to see the lab in the shell, start it with `CHUHSHELL_NETWORK_BUS=unix:path=/run/chuhshell-lab/bus`. only the Wi-Fi and Bluetooth service use that bus.

`cargo test -p shell --test ipc_stress -- --ignored` hammers the socket of the running shell with silent clients, slow clients, oversized and broken requests.

## license

licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

three fonts are embedded in the binary:

| font | used for | license |
| --- | --- | --- |
| a subset of Noto Sans CJK JP | kanji in `ink` | [SIL Open Font License 1.1](crates/shell/assets/decor-font-license.txt) |
| Departure Mono by Helena Zhang | the shell in `pixel` | [SIL Open Font License 1.1](crates/shell/assets/pixel-font-license.txt) |
| Spleen 8x16 by Frederic Cambus | kitty in `pixel` | [BSD 2-Clause](crates/shell/assets/terminal-font-license.txt) |
