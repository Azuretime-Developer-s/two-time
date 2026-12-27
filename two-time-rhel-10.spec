%global debug_package %{nil}

Name:           two-time
Version:        1.2.3
Release:        1%{?dist}
Summary:        lore-coding shell with Two Time vibe ꥟
License:        MIT
URL:            https://github.com/Azuretime-Developer-s/two-time
Source0:        https://github.com/Azuretime-Developer-s/two-time/archive/refs/tags/v1.2.3.tar.gz
BuildRequires:  cargo rust
Requires:       zsh
# Weak dependencies: a font with U+A95F, and git for the prompt segment
Recommends:     google-noto-fonts-all
Recommends:     git

# Font - Patches for Enterprise Linux (Depends on package name)

%description
A fragile cultist that holds a terrible secret. Bearing nothing other than a sleek dagger and a manic smile, they're able to earn a second life through risk and sacrifice.
Symbol ꥟ (U+A95F) everywhere. Own theme NOT p10k: ꥟ user@host path {branch} ꥟
Themes: azuretime, spawn and every Forsaken character.
Login shell via chsh -s /usr/bin/two-time - GLORY TO THE SPAWN

%prep
%autosetup -n %{name}-%{version}

%build
cargo build --release --locked

%install
install -Dm755 target/release/two-time-shell %{buildroot}%{_bindir}/two-time 2>/dev/null || install -Dm755 target/release/two-time %{buildroot}%{_bindir}/two-time
install -Dm644 LICENSE %{buildroot}%{_datadir}/licenses/%{name}/LICENSE || install -Dm644 LICENSE.md %{buildroot}%{_datadir}/licenses/%{name}/LICENSE || true
install -Dm644 README.md %{buildroot}%{_datadir}/doc/%{name}/README.md
install -Dm644 config/two-time.omp.json %{buildroot}%{_datadir}/examples/%{name}/two-time.omp.json

%post
if ! grep -q "/usr/bin/two-time" /etc/shells; then echo "/usr/bin/two-time" >> /etc/shells; fi
echo "  ꥟ two-time installed - chsh -s /usr/bin/two-time"

%files
%{_bindir}/two-time
%{_datadir}/licenses/%{name}/*
%{_datadir}/doc/%{name}/README.md
%{_datadir}/examples/%{name}/two-time.omp.json

%changelog
* Thu Dec 24 2026 Azuretime Developers - 1.2.2-1
- Prompt fixes, glyph fallbacks, optional oh-my-posh prompt
- Font is now a weak dependency
- Assisted by Claude

* Wed Dec 23 2026 Azuretime Developers - 1.2.1-1
- FreeBSD support
- two-time -c runs the command with /bin/sh
- Ctrl-C no longer exits the shell
- Assisted by Claude

* Wed Dec 23 2026 Azuretime Developers - 1.2.0-1
- Themes for all 21 Forsaken survivors and killers
- 2v12 (Double Trouble) roleplay mode
- Removed the startup missing-font check
- RHEL 8 and 9 spec files
- Ownership moved to Azuretime Developers
- Assisted by Claude

* Tue Nov 24 2026 TwoTimeMilestone4 - 1.1.1-3
- *GASP* CURSE YOU!! Fixed dependencies again!!

* Tue Nov 24 2026 TwoTimeMilestone4 - 1.1.1-2
- Fix EL9 font dependencies issue: spilted packages for EL8, EL9 and EL10

* Thu Nov 5 2026 TwoTimeMilestone4 - 1.1.1-1
- Added:
+ HelperBot into Forsaken Roleplay (According to Forsaken Wiki)
- This version also extended supports for Mageia 10 and Cauldron (Development branch)

* Wed Nov 4 2026 TwoTimeMilestone4 - 1.1.0-1
- Added:
+ Launch roleplay directly with two-time rp or the aliases roleplay and forsaken; the shell also supports rp.
+ Quick-start lore encounters, select characters and maps, and browse the Forsaken Codex.
+ Roleplay features include freeform speech and emotes, character abilities, health and resource gauges, emotional stances, ambient events, and Two Time’s Second Life revival.
+ Added a shell help command documenting built-ins and roleplay options.
+ README now documents the roleplay roster, maps, features, and CLI usage.

* Mon Oct 26 2026 TwoTimeMilestone4 - 1.0.0-1
- Initial lore-coding release - own theme, no p10k, OSC fix
