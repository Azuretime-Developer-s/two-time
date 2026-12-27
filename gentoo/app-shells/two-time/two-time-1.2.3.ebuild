EAPI=8

CRATES="
	bitflags-2.13.2
	cfg-if-1.0.5
	cfg_aliases-0.1.1
	clipboard-win-5.5.0
	colored-2.2.0
	dirs-5.0.1
	dirs-sys-0.4.1
	endian-type-0.1.2
	errno-0.3.15
	error-code-3.4.0
	fd-lock-4.0.4
	getrandom-0.2.17
	home-0.5.12
	lazy_static-1.5.1
	libc-0.2.192
	libredox-0.1.25
	linux-raw-sys-0.12.1
	log-0.4.35
	memchr-2.8.4
	nibble_vec-0.1.0
	nix-0.28.0
	option-ext-0.2.0
	proc-macro2-1.0.107
	quote-1.0.47
	radix_trie-0.2.1
	redox_users-0.4.6
	rustix-1.1.7
	rustyline-14.0.0
	shlex-1.3.0
	smallvec-1.16.7
	syn-2.0.119
	thiserror-1.0.69
	thiserror-impl-1.0.69
	unicode-ident-1.0.27
	unicode-segmentation-1.14.0
	unicode-width-0.1.14
	utf8parse-0.2.2
	wasi-0.11.1+wasi-snapshot-preview1
	windows-link-0.2.1
	windows-link-0.101.0
	windows-sys-0.48.0
	windows-sys-0.52.0
	windows-sys-0.59.0
	windows-sys-0.61.2
	windows-sys-0.101.0
	windows-targets-0.48.5
	windows-targets-0.52.6
	windows_aarch64_gnullvm-0.48.5
	windows_aarch64_gnullvm-0.52.6
	windows_aarch64_msvc-0.48.5
	windows_aarch64_msvc-0.52.6
	windows_i686_gnu-0.48.5
	windows_i686_gnu-0.52.6
	windows_i686_gnullvm-0.52.6
	windows_i686_msvc-0.48.5
	windows_i686_msvc-0.52.6
	windows_x86_64_gnu-0.48.5
	windows_x86_64_gnu-0.52.6
	windows_x86_64_gnullvm-0.48.5
	windows_x86_64_gnullvm-0.52.6
	windows_x86_64_msvc-0.48.5
	windows_x86_64_msvc-0.52.6
"

inherit cargo

DESCRIPTION="Forsaken-themed login shell and roleplay game"
HOMEPAGE="https://github.com/Azuretime-Developer-s/two-time"
SRC_URI="
	https://github.com/Azuretime-Developer-s/two-time/archive/refs/tags/v${PV}.tar.gz -> ${P}.tar.gz
	${CARGO_CRATE_URIS}
"
S="${WORKDIR}/${PN}-${PV}"

LICENSE="MIT"
SLOT="0"
KEYWORDS="~amd64"

BDEPEND="virtual/rust"

src_compile() {
	cargo_src_compile --locked
}

src_install() {
	dobin "$(cargo_target_dir)/two-time"
	dodoc README.md CHANGELOG.md

	insinto /usr/share/examples/${PN}
	doins config/two-time.omp.json

	insinto /usr/share/licenses/${PN}
	doins LICENSE
}

pkg_postinst() {
	elog "To use two-time as your login shell, add /usr/bin/two-time to /etc/shells,"
	elog "then run: chsh -s /usr/bin/two-time"
}
