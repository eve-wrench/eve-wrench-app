<h1 align="center">EVE Wrench</h1>

<p align="center">
  <strong>A settings manager for EVE Online</strong><br>
  Back up, restore, sync, and edit your account and character settings, safely.
</p>

<p align="center">
  <img alt="CI" src="https://github.com/eve-wrench/eve-wrench-app/actions/workflows/ci.yml/badge.svg">
  <img alt="Latest release" src="https://img.shields.io/github/v/release/eve-wrench/eve-wrench-app?include_prereleases&sort=semver">
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-informational">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue">
</p>

---

<img width="1363" height="893" alt="EVE Wrench" src="https://github.com/user-attachments/assets/c8df4ab3-96cb-4bda-bc00-a72e43b43a51" />

## What it does

EVE stores every account and character's UI settings (overview, window layout,
probe formations, keybinds, and more) in local binary files. Managing those by
hand means copying opaque `.dat` files around and hoping you didn't clobber
something. EVE Wrench turns that into a safe, visual workflow.

- **🔄 Sync** settings from one account or character to many, and choose exactly
  which parts to copy
- **💾 Back up & restore** any account or character, with automatic backups
  before every change
- **🛰️ Edit probe formations** in a dedicated 3D editor, with presets, no client
  restart required
- **🤖 Set up drone groups** named with max-skill stats, picked from every drone
  in the game
- **🔕 Silence confirmations** like the low-sec jump warning, from a searchable
  list of every dialog with a "don't show again" box
- **🪟 Arrange window layouts** per character on a scaled copy of your screen
- **📤 Share** your overview, probe formations or other settings with friends,
  who see exactly what changes before importing
- **🗂️ Export & import** your whole setup as a single portable archive
- **🏷️ Identify** accounts and characters with ESI portraits and custom aliases
- **🌐 Every server**: Tranquility, Singularity, Thunderdome, and Serenity

## ❤️ Standing on the shoulders of TrueBrain

> **Everything EVE Wrench does beyond copying whole files exists because of
> [TrueBrain](https://github.com/TrueBrain).** His
> [blue-marshal-rs](https://github.com/TrueBrain/blue-marshal-rs) is a Rust
> implementation of EVE's `blue.Marshal` binary format, the thing that makes
> `core_user_*.dat` and `core_char_*.dat` files readable and writable at all.
> Building on CCP's previously published code, he worked out how the format fits
> together and built a lossless decode/encode round trip.
>
> Selective copying, the probe formation editor, and reading individual settings
> are all powered by his library. Thank you!

## Features

### 🔄 Settings sync

Pick a **source** account or character, add one or more **targets**, and copy in
one click. Account settings only copy to accounts and character settings only to
characters; the app enforces it.

**Selective copy.** Everything is copied by default, but each setting group has a
checkbox: **unchecked groups keep the target's own values.** So you can push your
overview, window layout, and suppressed dialogs everywhere without wiping a
character's hand-arranged module slots or typed search history. Only the groups
you select are touched; caches, per-station state, and edit history never
migrate, and every target is backed up first.

**Account groups**

| Group                        | What it copies                                                                             |
| ---------------------------- | ------------------------------------------------------------------------------------------ |
| Overview profiles            | Overview presets, tab setup, state colors, and column layout                               |
| Probe formations             | Custom probe scanner formations                                                            |
| Suppressed dialogs           | The "don't ask again" confirmation checkboxes                                              |
| Audio                        | Sound levels and muted sound categories                                                    |
| Camera & graphics            | Camera sensitivity and inertia, plus effect toggles (missiles, turrets, trails, asteroids) |
| Market & contracts           | Market filters, the market quickbar, and saved contract searches                           |
| Module slot layout           | HUD module arrangement and linked weapon groups (off by default)                           |
| Window tab groups            | Which windows are grouped together into tabs                                               |
| Search history & suggestions | Typed search history and autocomplete (off by default)                                     |

**Character groups**

| Group                        | What it copies                                                 |
| ---------------------------- | -------------------------------------------------------------- |
| Window layout                | Window positions, sizes, and open, stacked, or minimized state |
| Neocom sidebar               | The Neocom (left sidebar) button arrangement                   |
| Chat channels                | Your joined player chat channels                               |
| Info panels                  | In-flight, hangar, and structure info panel modes              |
| Docked panels                | Docked map and skill planner panel state                       |
| Search history & suggestions | Typed search history and autocomplete (off by default)         |

### 🗃️ Profiles

Each server has a row with its settings profiles. Pick one to see the accounts
and characters in it.

- **Create**, **duplicate**, **rename** and **delete** profiles. Deleted ones go
  to the system trash, and the default profile can't be renamed or deleted
- **Move** an account or character by dragging it onto another profile, or
  **copy**, move and **remove** it from its ⋯ menu. An entry the other profile
  already has is never overwritten, and removing saves a backup first

Close the clients using a profile before changing it: they write their settings
back on logout.

### 💾 Backups

- **Create** named backups from the ⋯ menu on any account or character
- **Restore** a backup to its original entity, or **apply** it to any compatible one
- **Restore to original profile** in the Backups tab also brings back an account or
  character that was removed from its profile
- **Bulk manage** in the Backups tab: sort by name or time, select multiple, and
  delete in one action
- **Automatic backups before changes**: toggle _"Back up before changes"_ in the
  settings menu (on by default); it guards selective copies and formation edits

Backups live inside EVE's own settings folders, so they're easy to find and
survive a reinstall of EVE Wrench.

### 🛰️ Probe formation editor

Open the ⋯ menu on any **account** and pick **Probe formations** to launch a
dedicated editor window (with the same custom title bar as the main app).

- **Presets** to start from: **Blank**, **Pinpoint**, **Drifter** (one probe
  parked behind the Drifter), and a **Directional** set that stacks all 8 probes
  along one axis (North, South, East, West, Up, Down)
- **Holographic 3D scanner** preview: drag to rotate, scroll to zoom anywhere in
  the pane, with compass axes (N/S · W/E · U/D), range rings, and a height tether
  under each probe. Theme-aware, light and dark
- **Precise editing**: per-probe coordinates in km, discrete scan ranges (0.25 to
  32 AU), reorder formations, and scale a whole formation (a negative factor
  shrinks it)
- **Safe saves**: writes re-encode the file losslessly, back it up first, and
  stay in sync live with the main window
- **Share** one formation or all of them as a file or as text to paste in chat,
  and import formations others shared with you

### 🤖 Drone groups

Open the ⋯ menu on any **account** and pick **Drone groups** to add custom drone
groups to the account in three steps.

- **Groups**: one group per drone family (Hobgoblin covers the T1, T2, navy and
  faction versions), one per EWAR effect and size (Light ECM, Heavy Stasis
  Web), plus logistics, mining, salvage and special drones, with their in-game
  icons
- **Naming**: pick a style or write a pattern such as
  `{name}[ | {damage}][ | {dps}][ | {speed}]`. Stats are the T2 drone at max
  skills, simulated with DarkFenX's [refine](https://github.com/DarkFenX/refine)
  engine: _Hobgoblin | Therm | 99dps | 4.2km/s_
- **Review** every group before saving. Groups are created empty: drag your
  drones into them in game. Your own groups are left alone, and a group that
  already holds drones is never removed

The drone data is regenerated after each EVE patch and picked up by the app
without an update.

### 🔕 Confirmations

Open the ⋯ menu on any **account** and pick **Confirmations** to choose which
dialogs stop showing up, the same as ticking "Don't show again" in game. The
list holds every dialog that has that box, with its in-game title and full
text, grouped into confirmations, warnings, notices and welcome pages. Search
or pick a group, then suppress or clear everything shown at once.

A suppressed dialog hands the client a stored answer, and that has to be the
button the game expects (Yes for Yes/No dialogs, OK for OK/Cancel ones). EVE
Wrench reads that from the client's code, so it only offers dialogs whose answer
it knows. Dialogs you already suppressed in game can always be turned back on.

### 🪟 Window layout editor

Open the ⋯ menu on any **character** and pick **Window layout** to see its
windows where the game puts them, Neocom included, on a scaled copy of the
screen they were saved on. Scroll to zoom and drag the background to pan.

- Drag windows to move them and drag their edges to resize them, with snapping
  to the screen border, the Neocom and other windows, or type exact positions
- Switch between **In space** and **Docked** to see the windows each shows:
  overviews and scanners in space, station services when docked
- Open, close, lock, minimize, compact mode and light background per window;
  chat stacks move as one
- The window list is grouped by purpose (in space, navigation, fleet and chat,
  inventory, market, character)

Log the character out before saving: the client writes its layout back on
logout.

## 📤 Sharing settings

Pick **Share settings...** from the ⋯ menu on any account or character, tick
what to share (overview profiles, probe formations, suppressed dialogs, audio,
window layout and more), and save it as a `.ewshare` file or copy it as text.
Chat channels and market settings start unticked because they can contain
private names.

The other person picks **Import shared settings...**, opens the file or pastes
the text, and sees what each group contains and what it would change before
anything is written. Ticked groups replace their own settings, except probe
formations, which are added next to the ones they already have.

## 🗂️ Import & export

Export **all** your settings, backups, and aliases into a single `.zip` archive
(with a checksummed manifest) to move between machines or share a setup. Importing
analyzes the archive first, showing new, unchanged, and conflicting files, and
lets you choose which conflicts to overwrite, backing up anything it replaces.

### 🏷️ Identity: portraits & aliases

- For **Tranquility** and **Singularity** characters, names, portraits, and
  corporations are pulled from EVE's **ESI** API (SISI mirrors TQ, so those
  resolve too)
- EVE doesn't store account names, only numeric IDs, so assign **aliases** to
  tell accounts apart. Aliases also help on servers where ESI isn't available
  (Thunderdome, Serenity). They're stored locally and persist

### 🌐 Cross-server support

| Server          | Description               |
| --------------- | ------------------------- |
| **Tranquility** | Main production server    |
| **Singularity** | Public test server        |
| **Thunderdome** | Tournament / event server |
| **Serenity**    | Chinese server            |

Each server's settings are separate; the app detects every installed server
automatically.

### ⚙️ Extras

- **Always Show Bracket Text**: show ship labels on all brackets in space, not
  just selected targets (handy for PvP awareness; may cost performance in 200+
  pilot fights; needs a client restart)
- **Update notifications**: the app checks GitHub at startup. Stable builds only
  see stable releases; **preview builds** (a pre-release version, marked with a
  _Preview_ badge in the title bar) are also told about newer previews

---

## Installation

Grab the latest build from [**Releases**](https://github.com/eve-wrench/eve-wrench-app/releases).

| OS          | File                                    | Notes                                                                                                            |
| ----------- | --------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| **macOS**   | `.dmg`                                  | Open and drag to Applications (Apple Silicon & Intel builds)                                                     |
| **Windows** | `.msi` / `-setup.exe` / `-portable.exe` | Run an installer, or the portable `.exe` (no install, no runtime dependencies) |
| **Linux**   | `.AppImage` / `.deb` / `.tar.gz`        | `chmod +x eve-wrench_*.AppImage && ./eve-wrench_*.AppImage`, or the tarball's plain binary                       |

On Arch-based distros, build a package from the bundled PKGBUILD:

```bash
git clone https://github.com/eve-wrench/eve-wrench-app.git
cd eve-wrench-app/packaging/aur
makepkg -si
```

If the app doesn't start, run it from a terminal with `RUST_LOG=debug` and include
the output in your issue. The same log is written to `eve-wrench.log` in the data
folder (`~/.local/share/com.timkunze.eve-wrench/` on Linux).

## Quick start

1. **Launch**: EVE Wrench scans for installations and lists every account and character
2. **Pick a server** with the tabs at the top
3. **Set a source** with the ↑ button on any row (or the ⋯ menu)
4. **Add targets** with the ↓ button on compatible rows
5. **Choose what to copy** in the right panel, then hit **Copy Settings**
6. **Back up first** from the ⋯ menu whenever you want a manual safety net

> **Tip:** Sort by name or modification time from the column headers, use
> _"Add all"_ to target a whole profile, and give accounts aliases so you're not
> staring at raw IDs.

---

## How EVE stores settings

EVE keeps all settings locally. Understanding the layout helps with manual
troubleshooting.

**Root directory**

| OS      | Path                                                                                                |
| ------- | --------------------------------------------------------------------------------------------------- |
| macOS   | `~/Library/Application Support/CCP/EVE/`                                                            |
| Windows | `%LocalAppData%\CCP\EVE\`                                                                           |
| Linux   | `~/.local/share/Steam/steamapps/compatdata/8500/pfx/drive_c/users/steamuser/AppData/Local/CCP/EVE/` |

**Inside a profile folder**

```
settings_Default/
├── core_user_12345678.dat      # Account settings (window layout, overview, audio)
├── core_char_90000001.dat      # Character settings (chat, info panels, dscan)
├── prefs.ini                   # Client preferences (some not exposed in-game)
└── backups/                    # EVE Wrench backups
    └── {name}_{user|char}_{id}_{timestamp}.bak
```

`core_user_*` files are keyed by **account** ID; `core_char_*` by **character** ID
(IDs of 90,000,000 and above are player characters). These `.dat` files are
`blue.Marshal` binary, which is exactly what blue-marshal-rs decodes.

---

## Development

**Prerequisites:** [Rust](https://rustup.rs/) stable. On Linux, GPUI also needs
`clang libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libvulkan1`.

```bash
git clone https://github.com/eve-wrench/eve-wrench-app.git
cd eve-wrench-app
cargo run -p eve-wrench
```

The workspace has two crates:

| Crate                     | Contents                                                                        |
| ------------------------- | ------------------------------------------------------------------------------- |
| `crates/eve-wrench-core`  | Settings discovery, backups, selective copy, formations, drone groups, confirmations, window layouts, archives, ESI, updates |
| `crates/eve-wrench`       | The desktop app, built with [GPUI](https://www.gpui.rs/) and [GPUI Kit](https://gpui-kit.com) |

**Commands**

| Command                                            | Description                        |
| -------------------------------------------------- | ---------------------------------- |
| `cargo run -p eve-wrench`                          | Run the app                        |
| `cargo test --workspace`                           | Run all tests                      |
| `cargo clippy --workspace --all-targets`           | Lint                               |
| `cargo fmt --all`                                  | Format                             |
| `cargo packager --release -p eve-wrench`           | Build installers ([cargo-packager](https://github.com/crabnebula-dev/cargo-packager)) |

Translations live in `crates/eve-wrench/locales` (English and Simplified Chinese).

**Drone data.** `crates/eve-wrench-core/data/drone_groups.json` is generated by
`tools/drone-catalog`, which downloads the SDE and simulates every drone with
refine. The tool is not part of the workspace: refine needs the nightly pinned in
its `rust-toolchain.toml`, and it is AGPL licensed, so it is never linked into
the app. Run `cargo run --release` in that folder to regenerate the file. The
_Drone catalog_ workflow checks daily for a new SDE build and opens a pull
request with the regenerated file; apps pick it up from `main` once merged.
It needs _Allow GitHub Actions to create and approve pull requests_ enabled in
the repository's Actions settings.

**Dialog data.** `crates/eve-wrench-core/data/confirmations.json` is generated by
`tools/dialog-catalog` from CCP's client CDN, no game install needed: the dialog
definitions, their English and Chinese texts, and the client code, which it
scans for the buttons each dialog is shown with. Run `cargo run --release` in
that folder to regenerate it. The _Dialog catalog_ workflow does the same for
each new client build and opens a pull request when the dialogs changed.

CI runs `cargo fmt`, `clippy -D warnings`, and `test` on every push and PR.

**Auto-updates.** Release builds install updates in place when the repository
has an updater signing key. Generate one with
`cargo packager signer generate --path eve-wrench-updater.key`, then add the
public key as the `UPDATER_PUBKEY` Actions variable and the private key and its
password as the `UPDATER_PRIVATE_KEY` and `UPDATER_PRIVATE_KEY_PASSWORD`
secrets. The release workflow then signs every package and publishes
`latest.json`. Without the key, the app still announces new releases and links
to the download page.

**Tech stack:** Rust, GPUI, GPUI Kit,
[blue-marshal](https://github.com/TrueBrain/blue-marshal-rs), EVE ESI, Lucide.

## License

MIT, see [LICENSE](LICENSE).

---

<p align="center">
  <sub>Not affiliated with CCP Games. EVE Online and all related logos are trademarks of CCP hf.</sub>
</p>
