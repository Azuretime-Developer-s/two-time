# AlmaLinux 10, x86_64_v2 only.
#
# Build this in an x86_64_v2 mock or COPR chroot (COPR: alma+epel-10-x86_64_v2).
# Compiler flags alone are not enough: on a v3 host the linker takes the
# x86-64-v3 ISA note from that host's glibc start files into the binary, and it
# then fails on older CPUs with "CPU ISA level is lower than required".

%global debug_package %{nil}

Name:           two-time
Version:        1.2.3
Release:        1%{?dist}.v2
Summary:        lore-coding shell with Two Time vibe
License:        MIT
URL:            https://github.com/Azuretime-Developer-s/two-time
Source0:        %{url}/archive/refs/tags/v%{version}.tar.gz

ExclusiveArch:  x86_64_v2

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  binutils
Recommends:     google-noto-sans-rejang-fonts
Recommends:     git

%description
A small interactive login shell written in Rust, themed on the Roblox game
Forsaken. It is not a POSIX shell; "two-time -c" is handed to /bin/sh.
This build targets x86-64-v2 CPUs.

%prep
# Fail early in the wrong chroot.
if [ "%{_target_cpu}" != "x86_64_v2" ]; then
    echo "ERROR: build in an x86_64_v2 chroot, not %{_target_cpu}" >&2
    exit 1
fi
%autosetup -n %{name}-%{version}

%build
export CFLAGS="%{optflags} -march=x86-64-v2"
export RUSTFLAGS="-C target-cpu=x86-64-v2 -C target-feature=-avx,-avx2,-bmi1,-bmi2,-f16c,-fma,-lzcnt,-movbe"
cargo build --release --locked

%install
install -Dm755 target/release/two-time %{buildroot}%{_bindir}/two-time
install -Dm644 config/two-time.omp.json %{buildroot}%{_datadir}/examples/%{name}/two-time.omp.json

%check
notes=$(LC_ALL=C readelf -n target/release/two-time)
echo "$notes"
if echo "$notes" | grep 'ISA needed' | grep -Eq 'x86-64-v(3|4)'; then
    echo "ERROR: the binary requires x86-64-v3 or newer" >&2
    exit 1
fi

%post
grep -qx '%{_bindir}/two-time' /etc/shells 2>/dev/null || echo '%{_bindir}/two-time' >> /etc/shells

%postun
# $1 is 0 on removal and 1 on upgrade.
if [ "$1" -eq 0 ] && [ -f /etc/shells ]; then
    sed -i '\|^%{_bindir}/two-time$|d' /etc/shells
fi

%files
%license LICENSE
%doc README.md CHANGELOG.md
%{_bindir}/two-time
%{_datadir}/examples/%{name}/

%changelog
* Thu Dec 24 2026 Azuretime Developers - 1.2.2-1.v2
- First AlmaLinux 10 x86_64_v2 spec
- Assisted by Claude
