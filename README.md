# ꥟ two-time — lore-coding
> [!WARNING]
> **Fan-made project notice:** Milestone4TwoTime Linux and `two-time` are unofficial fan projects, not affiliated with or endorsed by Roblox, *Forsaken*, or their developers. Two Time, Azure, The Spawn cult lore, and the Family Home for the Reborn are fictional roleplay themes—not real cult or religious beliefs. The maintainer is not a Spawnist; this is roleplay and a Linux hobby only.
>
> `two-time` is a custom Rust login shell and roleplay project. Use it at your own risk. Back up your system before installation and do not use it on production systems.

<!-- ALL-CONTRIBUTORS-BADGE:START - Do not remove or modify this section -->
[![All Contributors](https://img.shields.io/badge/all_contributors-2-orange.svg?style=flat-square)](#contributors-)
<!-- ALL-CONTRIBUTORS-BADGE:END -->

![Roblox Forsaken](https://img.shields.io/badge/Roblox-Forsaken-000000?style=for-the-badge&logo=roblox&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Custom_Shell-CEA185?style=for-the-badge&logo=rust&logoColor=black)
![Linux](https://img.shields.io/badge/Linux-Login_Shell-FCC624?style=for-the-badge&logo=linux&logoColor=black)
![Lore Coding](https://img.shields.io/badge/Lore--Coding-꥟_Verified-5A6A8A?style=for-the-badge)
![License MIT](https://img.shields.io/badge/License-MIT-40826D?style=for-the-badge)

> **A fragile cultist that holds a terrible secret. Bearing nothing other than a sleek dagger and a manic smile, they're able to earn a second life through risk and sacrifice.** — FORSAKEN Wiki

This is **NOT vibecoding**. This is **lore-coding**.

A custom Linux login shell built in Rust with Two Time vibe from FORSAKEN. Symbol `꥟` (U+A95F) everywhere. Lore-checked from official FORSAKEN Wiki. Works with `chsh -s /usr/bin/two-time`.

MIT License — Maintained by [Azuretime Developers](https://github.com/Azuretime-Developer-s/), originally by TwoTimeMilestone4

---

## ꥟ Lore — verified from FORSAKEN Wiki

- **Two Time**: pale-skinned Robloxian with **Dark Slate Blue** messy scene hair and black fingerless gloves, along with a dark blue sleeveless shirt and pants. Holds Ghostfire Dagger. Sacrificed [...]
- **Azure (Azurewrath)**: full name is Azurewrath, which is a deep shade of purple-blue. This is why Azure is in a different shade of purple rather than actually being azure colored. Black-skinned[...]
- **The Spawn**: fake god of Family Home For The Reborn (formerly Spawn Cult). Ritual = Spawn Point + Oblation via dagger. When second life activated, antlers glow neon white and a spawn appears o[...]
- **Family Home For The Reborn**: formerly Spawn Cult. Belief: sacrificing grants second life from The Spawn. GLORY TO THE SPAWN.

All descriptions verified from FORSAKEN Wiki.

---

## ꥟ Prompt options — v1.2.3

| Variable | Effect |
| --- | --- |
| `TWO_TIME_GLYPH` | Replaces `꥟`; set it empty to hide the glyph |
| `TWO_TIME_ASCII=1` | Uses `*` and ASCII ahead/behind marks (also with `TERM=dumb`) |
| `TWO_TIME_PROMPT=oh-my-posh` or `TWO_TIME_OH_MY_POSH=1` | Draws the prompt with oh-my-posh |
| `TWO_TIME_OH_MY_POSH_CONFIG` | oh-my-posh config file; else `POSH_THEME`, else `~/.config/two-time/two-time.omp.json` |

See the [oh-my-posh tutorial](#-oh-my-posh-tutorial) below. An example config is in [`config/two-time.omp.json`](config/two-time.omp.json). If oh-my-posh or the config is missing or fails, the built-in prompt is used.

`꥟` (U+A95F) is in the Rejang block, so the font to install is **Noto Sans Rejang**.

---

## ꥟ oh-my-posh tutorial

two-time 1.2.2 or newer can draw its prompt with [oh-my-posh](https://ohmyposh.dev). These steps are for Linux; oh-my-posh with two-time has not been tried on FreeBSD.

**1. Check your version**

```sh
two-time --version
```

If it is older than 1.2.2, or the command opens the shell instead, build from source:

```sh
git clone https://github.com/Azuretime-Developer-s/two-time
cd two-time
cargo build --release --locked
sudo install -m755 target/release/two-time /usr/bin/two-time
```

**2. Install oh-my-posh** in a directory a login shell searches ([official instructions](https://www.ohmyposh.dev/docs/installation/linux)):

```sh
curl -s https://ohmyposh.dev/install.sh | sudo bash -s -- -d /usr/local/bin
```

**3. Copy the example config**, from inside the clone:

```sh
mkdir -p ~/.config/two-time
cp config/two-time.omp.json ~/.config/two-time/
```

RPM packages of 1.2.3 install it at `/usr/share/examples/two-time/two-time.omp.json`.

**4. Try it**

```sh
TWO_TIME_OH_MY_POSH=1 two-time
```

**5. Keep it on**

two-time does not read this variable from `~/.zshrc` or `~/.profile`.

- If you start two-time from zsh, add `export TWO_TIME_OH_MY_POSH=1` to `~/.zshrc`.
- If two-time is your login shell, add `TWO_TIME_OH_MY_POSH=1` to `/etc/environment` (read at login on most Linux distributions), then log in again.

**Use another theme**

Point to any local config file:

```sh
export TWO_TIME_OH_MY_POSH_CONFIG="$HOME/themes/mytheme.omp.json"
```

**Still seeing the built-in prompt?**

two-time falls back to it silently.

- Check that `oh-my-posh version` works and the config file is valid JSON.
- `POSH_THEME`, if already set, is used instead of `~/.config/two-time/two-time.omp.json`.
- `TERM=dumb` turns oh-my-posh off.
- A render that takes over 2 seconds is dropped.

Right-aligned blocks do not work, and `TWO_TIME_GLYPH` does not change an oh-my-posh theme: edit the `꥟` in the JSON file.

---

## ꥟ Features — v1.2.0

- Real login shell: `/usr/bin/two-time` + `/etc/shells` + `chsh`
- Symbol `꥟` everywhere, Noto font recommended for U+A95F — **no Powerlevel10k, no Nerd Font needed**
- Own theme — NOT p10k — ` ꥟  user@host path {branch}  ꥟ ` — no `` double sep bug, no `||` fallback, no `[]` brackets
- Dynamic `user@host` — reads real USER + HOSTNAME from `$HOSTNAME` / `hostname` / `/etc/hostname`, not hardcoded `azure@void`
- OSC title `\x1b]0;...\x07` printed **separately** from prompt — fixes cursor bug where `sudo` appeared far right
- Builtins: `cd`, `clear` / `respawn` / `spawn`, `exit`, `help`, and `rp` / `roleplay` / `forsaken`
- TUI Forsaken Roleplay: Interactive encounters between Killers and Survivors verified from https://forsaken.wiki
- External command execution + history via rustyline
- Shared config: `~/.zshrc` (`TWO_TIME_THEME`) + `~/.config/two-time/config` — both zsh and Rust shell read it
- Theme switch changes colors: `two-time theme <name>` writes to both config files
- Fixed quote escaping bug: `trim_matches(|c| c == '"' || c == '\'')`

---

## ꥟ Themes — lore colors — theme also changes color

| Theme | Colors | Lore |
| --- | --- | --- |
| `azuretime` | azure blue #7AA5D6 + crimson #8B2635 | Blend — Family Home For The Reborn |
| `two_time` | Dark Slate Blue #5A6A8A + dark blue #1E2A3A + black | Dark Slate Blue hair, dark blue shirt, black gloves |
| `azure` | deep purple-blue #6A4C93 + black skin #0A0A0A + purple torso #3A2A4A + neon white | Azurewrath — deep purple-blue |
| `spawn` | neon white #E0E0E0 + black #0A0A0A + gray | Spawn emblem glowing neon white |
| `chance` | #D4AF37 + #6E6E6E, error #B22222 | Chance |
| `shedletsky` | #F2C14E + #A05A2C, error #C0392B | Shedletsky |
| `elliot` | #E5533D + #F4C542, error #8B0000 | Elliot |
| `guest1337` | #6B8E23 + #556B2F, error #B03A2E | Guest 1337 |
| `noob` | #F5CD30 + #0D69AC, error #C4281C | Noob |
| `007n7` | #4FA3D1 + #8C6D46, error #C0392B | 007n7 |
| `builderman` | #F28C28 + #2E86C1, error #C0392B | Builderman |
| `dusekkar` | #F39C12 + #7D3C98, error #C0392B | Dusekkar |
| `jane_doe` | #C9B8A8 + #8E6C88, error #A93226 | Jane Doe |
| `taph` | #B7950B + #5D6D7E, error #922B21 | Taph |
| `veeronica` | #FF4FA3 + #00C2D1, error #C0392B | Veeronica |
| `helperbot` | #7FDBFF + #AAB7B8, error #E74C3C | Helperbot |
| `slasher` | #7A8B5A + #8B2500, error #CC0000 | Slasher |
| `c00lkidd` | #FF2A00 + #FFB000, error #FFFFFF | c00lkidd |
| `john_doe` | #FFE600 + #7A7A7A, error #FF0033 | John Doe |
| `1x1x1x1` | #00FF66 + #0B8F4D, error #FF0000 | 1x1x1x1 |
| `guest666` | #D00000 + #6A040F, error #FFBA08 | Guest 666 |
| `noli` | #9D4EDD + #5A189A, error #E0AAFF | Noli |
| `nosferatu` | #A4161A + #4A4E69, error #F2E9E4 | Nosferatu |

Character colors are fan picks, not official values.

---

## ꥟ Install Noto (recommended, to display ꥟)

Only `꥟` needs Noto — no Powerline/Nerd Font needed anymore:

```
# Ubuntu / Debian / Mint
sudo apt install fonts-noto fonts-noto-extra -y

# Arch / CachyOS
sudo pacman -S noto-fonts noto-fonts-extra

# Fedora / RHEL
sudo dnf install google-* -y

# openSUSE
sudo zypper install google-*
```

---

## ꥟ Install Shell — from COPR

On Fedora, RHEL and Mageia enable the COPR repository and install the package:

```
sudo dnf copr enable milestone4twotime/two-time
sudo dnf install two-time
```

On openSUSE, since they're using zypper instead of dnf, enable the COPR repository and install the package:

```
sudo zypper ar --refresh https://copr.fedorainfracloud.org/coprs/milestone4twotime/two-time/repo/opensuse-tumbleweed/milestone4twotime-two-time-opensuse-tumbleweed.repo (openSUSE Tumbleweed)
sudo zypper ar --refresh https://copr.fedorainfracloud.org/coprs/milestone4twotime/two-time/repo/opensuse-leap-16.0/milestone4twotime-two-time-opensuse-leap-16.0.repo (openSUSE Leap 16.0)
sudo zypper install two-time
```

[COPR repository](https://copr.fedorainfracloud.org/coprs/milestone4twotime/two-time/)

---

## ꥟ Install Shell — FreeBSD

With an up-to-date ports tree, from a clone of this repository, as root:

```
cp -R freebsd/shells/two-time /usr/ports/shells/
cd /usr/ports/shells/two-time
make makesum
make install clean
chsh -s /usr/local/bin/two-time your_user
```

The port adds `two-time` to `/etc/shells`. It is not in the official ports tree.

---

## ꥟ Install Shell — Gentoo

From a clone of this repository, create a local overlay and install the ebuild:

```sh
sudo eselect repository create local
sudo mkdir -p /var/db/repos/local/app-shells/two-time
sudo cp gentoo/app-shells/two-time/two-time-1.2.3.ebuild \
  /var/db/repos/local/app-shells/two-time/
sudo ebuild /var/db/repos/local/app-shells/two-time/two-time-1.2.3.ebuild manifest
sudo emerge --ask =app-shells/two-time-1.2.3
```

To use it as your login shell, add `/usr/bin/two-time` to `/etc/shells` and run:

```sh
chsh -s /usr/bin/two-time
```

The ebuild installs the example oh-my-posh config at
`/usr/share/examples/two-time/two-time.omp.json`.

---

## ꥟ Install Shell — from GitHub

```
git clone https://github.com/Azuretime-Developer-s/two-time.git
cd two-time

cargo build --release
sudo cp target/release/two-time /usr/bin/two-time
# or target/release/two-time if Cargo.toml name is two-time
sudo cp target/release/two-time /usr/bin/two-time 2>/dev/null || true

sudo chmod +x /usr/bin/two-time
grep -q "/usr/bin/two-time" /etc/shells || echo "/usr/bin/two-time" | sudo tee -a /etc/shells
chsh -s /usr/bin/two-time
```

---


## ꥟ Known Issues & Fixes

### 1. `azure@void` hardcoded
**Issue:** Prompt showed `azure@void` instead of real user.
**Fix:** `get_user()` from `$USER` + `get_host()` from `$HOSTNAME` / `hostname` / `/etc/hostname` — now `twotimems4@AzuretimePC`

### 2. Double separator ``
**Issue:** `... main   ꥟` — two `` in a row.
**Fix:** `seg()` already adds separator to `final_bg`, removed extra separator — now `p + sym` only

### 3. `[]` brackets around user@host
**Issue:** `[twotimems4@AzuretimePC]` looked p10k-like.
**Fix:** Own theme removed `[]` — now ` ꥟  twotimems4@AzuretimePC ~/path {branch}  ꥟ `

### 4. `||` and boxes for `` / `󰘬`
**Issue:** `||` or square boxes when Powerline/Nerd Font missing.
**Fix:** Own theme uses no Powerline — only `꥟` from Noto. Only need `google-*` / `fonts-noto`

### 5. Cursor far right — `sudo` appears at end of line
**Issue:** ` ꥟  ...  ꥟                      sudo` — cursor miscalculated.
**Cause:** OSC title was inside prompt string, `rustyline` counted it as visible length.
**Fix:** `th.title()` prints OSC separately via `print!()` + `flush()` before `readline()`

### 6. Quote escaping
**Issue:** `trim_matches(''')` — broken `'`
**Fix:** `trim_matches(|c| c == '"' || c == '\'')`

---


## ꥟ TUI Forsaken Roleplay — Killer vs Survivor

An interactive TUI roleplay system lore-coded directly from [FORSAKEN Wiki](https://forsaken.wiki).

- **Play as Survivor (All 13 as of Update 5.3.0 / November 2026)**:
  - **Two Time** (Sentinel/Survivalist — Ghostfire Dagger, Oblation gauge, Second Life ritual: *"Never again shall I wonder. Never again shall I hurt. Never again shall I love."*)
  - **Chance** (Sentinel — Loaded revolver & coin-flip trick shots)
  - **Shedletsky** (Sentinel — Telamon Illumina sword, fried chicken feast & admin roar)
  - **Elliot** (Support — Pizza delivery boxes, healing & scalding sauce throw)
  - **Guest 1337** (Sentinel — Tactical riot shield & combat knuckles)
  - **Noob** (Survivalist — Bloxy Cola chugging, panic dodges & iconic "OOF!")
  - **007n7** (Survivalist — Holographic decoys, packet desync, adoptive father of c00lkidd)
  - **Builderman** (Support — Master architect, automated Stud Sentries & Medical Dispensers)
  - **Dusekkar** (Support — Arch-engineer, Golden Ban Hammer & Spawn Protection shields)
  - **Jane Doe** (Sentinel/Support — March 18th investigator, Cabin files & Flashlight taser)
  - **Taph** (Support — Strategic trapper, spring-loaded snares & caltrop scatter)
  - **Veeronica** (Survivalist/Mobility — Rebellious cyber-skater, jet-board kickflips & bumper mode)
  - **Helperbot / Helpy** (Support — Rebuilt Welcome to Roblox Building assistant, Radar scans, Pulse Regen/Resist, Inspire Haste V aura. 650 PP)

- **Play as Killer (All 8 as of November 2026)**:
  - **Azure / Aspen** (Trapper/Area Denial — Spawn Cult botanist sacrificed by Two Time, 4 black tentacles & Seeker Bulbs)
  - **Slasher / Project 13** (Attrition — Undead behemoth guided by the Necrobloxicon, machete & chainsaw)
  - **c00lkidd** (Versatile/Starter — Leader of Team c00lkidd, Walkspeed Override & flaming pizza minions)
  - **John Doe** (Trapper/Set-play — March 18th glitch myth, digital corrupt spikes & crash protocol)
  - **1x1x1x1** (Ranged/Attrition — 4th-dimensional cosmic deity, shattered emerald blades of entropy)
  - **Guest 666** (Burst/Snowball — Demonic banned guest, infernal cries, obsidian claws & blood frenzy)
  - **Noli** (Rushdown/Deception — 2010 platform myth, Void Star decay, Void Rush & hallucination phantoms)
  - **Nosferatu** (Sin of Gluttony — Blood Hook chain impalement, vampiric life drain & cataclysmic blood surge)

- **Canonical Maps (14 Arenas from forsaken.wiki)**:
  - Reborn Family Abode (Family Home For The Reborn / Altar of The Spawn)
  - Overgrown Botanical Conservatory (Aspen's Greenhouse)
  - Glass Houses (Classic Roblox transparent arena)
  - Roblox HQ (Corporate cubicles & rainy rooftop)
  - Builder Brothers Pizza (Haunted restaurant & brick ovens)
  - Bloodfell Manor (Gothic vampire estate)
  - Familiar Ruins (Ancient Robloxia altars)
  - Natural Disaster Island (Cataclysm watchtower & acid storms)
  - Cake Factory (Industrial mixers & conveyor belts)
  - Yorick's Resting Place (Haunted graveyard & crypts)
  - Area 51 (Underground containment bunkers)
  - Sword Fight on the Heights (SFOTH skybridges)
  - Underground War (Trenches & mud bunkers)
  - Planet Voss (Alien crimson dust wasteland)

- **Mutual Roleplay Features**:
  - Freeform speech & emote input (`*grips dagger* "Aspen..."`)
  - Canonical voice lines & quotes verified from [FORSAKEN Wiki](https://forsaken.wiki)
  - 60 unique character abilities with health bars, resource gauges, and Two Time's Second Life revival
  - Emotional stances: Defiant, Sorrowful/Regretful, Fanatical (Glory to The Spawn), Cold & Calculating, Terrified/Panicked, Mocking & Taunting
  - Full in-game Forsaken Codex
  - Mid-session map relocation with dynamic ambient events

- **CLI & Shell Commands**:
  ```bash
  # Launch interactive Forsaken Roleplay
  two-time rp

  # Quick start canonical lore clashes
  two-time rp quick
  two-time rp codex
  two-time rp 2v12
  two-time rp 2v12 --survivor noob --killer azure --killer2 noli
  two-time rp --survivor twotime --killer azure --map reborn
  two-time rp --role killer --survivor 007n7 --killer coolkidd --map robloxhq

  # Inside the two-time shell:
  rp
  rp quick
  rp codex
  rp help
  ```

---

## ꥟ Usage

```
two-time --list-themes
two-time theme azuretime
two-time theme two_time
two-time theme azure
two-time theme spawn

# shared zshrc config - both shells read this
echo 'export TWO_TIME_THEME="azuretime"' >> ~/.zshrc
source ~/.zshrc
```

---

## ꥟ Prompt — final own theme, not p10k

```
 ꥟  twotimems4@AzuretimePC ~/two-time-shell {main}  ꥟ 
```

- `user@host` — real USER + HOSTNAME, no `azure@void`
- `path` — current dir with ~ for home, e.g. `~/two-time-shell`
- `{branch}` — git branch if inside repo, e.g. `{main}`
- `꥟` — blue/purple/white when ok, red when error
- No ``, no `||`, no `[]`, no double ``

---

## ꥟ Why lore-coding not vibecoding?

Vibecoding = prompt "make cool two time shell" → random colors + † → done, hardcoded `azure@void`, `` double sep, cursor far right with sudo, fails OBS with no internet.

Lore-coding = search FORSAKEN Wiki official colors, fix ꥟ glyph check, correct package managers per distro (dnf vs zypper), fix `azure@void` to dynamic USER@HOST, fix double , fix OSC cur[...]

GLORY TO THE SPAWN — ꥟

## Contributors ✨

Thanks goes to these wonderful people ([emoji key](https://allcontributors.org/en/reference/emoji-key/)):

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/randomcr3o"><img src="https://avatars.githubusercontent.com/u/94728590?v=4&size=100" width="100px" height="100px" alt="randomcreo"/><br /><sub><b>randomcreo</b></sub></a><br /><a href="https://github.com/Azuretime-Developer-s/two-time/commits?author=randomcr3o" title="Code">💻</a> <a href="https://github.com/Azuretime-Developer-s/two-time/commits?author=randomcr3o" title="Tests">⚠️</a> <a href="https://github.com/Azuretime-Developer-s/two-time/pulls?q=is%3Apr+reviewed-by%3Arandomcr3o" title="Reviewed Pull Requests">👀</a> <a href="https://github.com/Azuretime-Developer-s/two-time/issues?q=author%3Arandomcr3o" title="Bug reports">🐛</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/AmarahForsakenRBLX"><img src="https://avatars.githubusercontent.com/u/361131138?v=4&size=100" width="100px" height="100px" alt="Elder Amarah (Taken)"/><br /><sub><b>Elder Amarah (Taken)</b></sub></a><br /><a href="https://github.com/Azuretime-Developer-s/two-time/commits?author=AmarahForsakenRBLX" title="Code">💻</a> <a href="https://github.com/Azuretime-Developer-s/two-time/commits?author=AmarahForsakenRBLX" title="Tests">⚠️</a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->

This project follows the [all-contributors](https://github.com/all-contributors/all-contributors) specification. Contributions of any kind welcome!
