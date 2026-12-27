# v1.2.3

> **Assisted by GitHub Copilot**

## Added
- Gentoo Linux ebuild and installation instructions, with the example oh-my-posh config installed at `/usr/share/examples/two-time/two-time.omp.json`.

## Changed
- Cargo and RPM package metadata updated to version 1.2.3.

# v1.2.2 — Released

> **Assisted by Claude**

## Fixed
- Ctrl-C pressed while the prompt was being built killed the shell.
- `-lc` and `-l -c` started an interactive shell instead of running the command.
- `-c` crashed on arguments that are not UTF-8.
- The home directory was shortened inside sibling names (`/home/bob2` showed as `~2`).
- Control characters in directory or branch names reached the terminal.
- A detached HEAD showed no git segment.
- A slow `git` could stall the prompt; it now gives up after 1 second.
- The prompt ran a repository's `core.fsmonitor` command through `git`.

## Added to the prompt
- Exit status number, root indicator, SSH indicator.
- Git dirty, ahead and behind state.
- Background jobs count, with `command &` to start a background job (no `fg`/`bg`).
- `TWO_TIME_GLYPH`, `TWO_TIME_ASCII=1` and `TERM=dumb` fallbacks for the `꥟` glyph.
- Optional oh-my-posh prompt, with `config/two-time.omp.json` as an example.

## Also
- `two-time --version`.
- AlmaLinux 10 x86_64_v2 spec.
- The font is a weak dependency in the RPM specs.
- `Cargo.lock` is committed.
- The FreeBSD port's license is `MIT`.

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
