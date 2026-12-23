# v1.2.1 — 2026-12-23

> **Assisted by Claude**

## Added
- FreeBSD support, with a port in `freebsd/shells/two-time` and a GitHub Actions workflow that builds the package.

## Fixed
- `two-time -c "command"` runs the command with `/bin/sh`, so `scp`, `ssh host command` and `su -c` work when two-time is the login shell.
- Ctrl-C drops the current line, or interrupts the running command, without exiting the shell.
- A command killed by a signal is reported as failed.

# v1.2.0 — 2026-12-23

> **Assisted by Claude**

## Added
- Themes for all 13 survivors and 8 killers, including `1x1x1x1`, `john_doe` and `jane_doe`, with hex colors (fan picks, not official values). Character aliases work too.
- 2v12 "Double Trouble" mode: two killers, 30% lower killer damage, partner attacks every second turn, `7` switches killer. Start with `two-time rp 2v12` or `--killer2 <name>`. It models the killer duo, not a full 12-survivor lobby.
- RHEL 8 and RHEL 9 spec files.
- `theme <name>` now works inside the shell.

## Changed
- Ownership moved to [Azuretime Developers](https://github.com/Azuretime-Developer-s/). Originally created by TwoTimeMilestone4.
- All spec files and the crate are now version 1.2.0.
- The welcome banner uses the active theme's color.

## Removed
- The missing-font (U+A95F) warning. `two-time` no longer exits when the font check fails. Install a Noto font if the `꥟` symbol shows as a box.

## Fixed
- Unknown theme names are reported by `two-time theme` instead of being saved.
