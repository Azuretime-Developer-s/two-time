// MIT - TwoTimeMilestone4 - OWN theme, NOT p10k - lore-coding + OSC fix
use colored::Colorize;
use crate::rp::{KillerData, KillerId, SurvivorData, SurvivorId};
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What the shell knows about itself when it draws a prompt.
pub struct Status {
    pub last: i32,
    pub jobs: usize,
}

/// Runs a prompt helper. Gives up after `limit`, so a hung helper cannot hang the shell.
pub fn capture(cmd: &mut Command, limit: Duration) -> Option<String> {
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = out.read_to_end(&mut buf);
        let _ = tx.send(buf);
    });
    let deadline = Instant::now() + limit;
    let buf = rx.recv_timeout(limit).ok();
    while buf.is_some() && Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(s)) if s.success() => return buf.map(|b| String::from_utf8_lossy(&b).into_owned()),
            Ok(Some(_)) | Err(_) => break,
            Ok(None) => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

pub fn is_dumb() -> bool { std::env::var("TERM").is_ok_and(|t| t == "dumb") }
fn ascii_only() -> bool { is_dumb() || std::env::var("TWO_TIME_ASCII").is_ok_and(|v| v == "1") }

fn pick_glyph(custom: Option<String>, ascii: bool) -> String {
    match custom {
        Some(g) => clean(&g),
        None if ascii => "*".to_string(),
        None => Theme::SYMBOL.to_string(),
    }
}

/// TWO_TIME_GLYPH (empty hides it), then TWO_TIME_ASCII=1 or TERM=dumb, then U+A95F.
pub fn glyph() -> String { pick_glyph(std::env::var("TWO_TIME_GLYPH").ok(), ascii_only()) }

/// Drops control characters, so a directory or branch name cannot drive the terminal.
pub fn clean(s: &str) -> String { s.chars().map(|c| if c.is_control() { '?' } else { c }).collect() }

#[derive(Debug, Default, PartialEq)]
struct Git { branch: String, dirty: bool, ahead: u32, behind: u32 }

fn parse_git(out: &str) -> Option<Git> {
    let mut g = Git::default();
    let mut oid = "";
    for line in out.lines() {
        if let Some(v) = line.strip_prefix("# branch.oid ") { oid = v; }
        else if let Some(v) = line.strip_prefix("# branch.head ") { g.branch = v.to_string(); }
        else if let Some(v) = line.strip_prefix("# branch.ab ") {
            let mut n = v.split_whitespace().map(|x| x.trim_start_matches(['+', '-']).parse().unwrap_or(0));
            g.ahead = n.next().unwrap_or(0);
            g.behind = n.next().unwrap_or(0);
        } else if !line.starts_with('#') && !line.is_empty() { g.dirty = true; }
    }
    if g.branch == "(detached)" { g.branch = format!(":{}", oid.get(..7)?); }
    (!g.branch.is_empty()).then_some(g)
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct Theme {
    pub name: &'static str,
    pub ok: &'static str,
    pub err: &'static str,
    pub welcome: &'static str,
    pub desc: &'static str,
    pub user_col: (u8,u8,u8),
    pub path_col: (u8,u8,u8),
    pub git_col: (u8,u8,u8),
    pub sym_ok: (u8,u8,u8),
    pub sym_err: (u8,u8,u8),
}

// name, ok, err, desc, main, accent, error. Colors are fan picks, not official values.
type Row = (&'static str, &'static str, &'static str, &'static str, (u8,u8,u8), (u8,u8,u8), (u8,u8,u8));
const CHARACTER_THEMES: &[Row] = &[
    ("chance", "jackpot", "busted", "Chance", (212,175,55), (110,110,110), (178,34,34)), // #D4AF37 #6E6E6E #B22222
    ("shedletsky", "crispy", "dropped", "Shedletsky", (242,193,78), (160,90,44), (192,57,43)), // #F2C14E #A05A2C #C0392B
    ("elliot", "delivered", "cold pizza", "Elliot", (229,83,61), (244,197,66), (139,0,0)), // #E5533D #F4C542 #8B0000
    ("guest1337", "holding", "down", "Guest 1337", (107,142,35), (85,107,47), (176,58,46)), // #6B8E23 #556B2F #B03A2E
    ("noob", "ok", "OOF", "Noob", (245,205,48), (13,105,172), (196,40,28)), // #F5CD30 #0D69AC #C4281C
    ("007n7", "patched", "desynced", "007n7", (79,163,209), (140,109,70), (192,57,43)), // #4FA3D1 #8C6D46 #C0392B
    ("builderman", "built", "demolished", "Builderman", (242,140,40), (46,134,193), (192,57,43)), // #F28C28 #2E86C1 #C0392B
    ("dusekkar", "shielded", "banned", "Dusekkar", (243,156,18), (125,60,152), (192,57,43)), // #F39C12 #7D3C98 #C0392B
    ("jane_doe", "filed", "redacted", "Jane Doe", (201,184,168), (142,108,136), (169,50,38)), // #C9B8A8 #8E6C88 #A93226
    ("taph", "armed", "sprung", "Taph", (183,149,11), (93,109,126), (146,43,33)), // #B7950B #5D6D7E #922B21
    ("veeronica", "shredded", "wiped out", "Veeronica", (255,79,163), (0,194,209), (192,57,43)), // #FF4FA3 #00C2D1 #C0392B
    ("helperbot", ":D", "D:", "Helperbot", (127,219,255), (170,183,184), (231,76,60)), // #7FDBFF #AAB7B8 #E74C3C
    ("slasher", "hunted", "escaped", "Slasher", (122,139,90), (139,37,0), (204,0,0)), // #7A8B5A #8B2500 #CC0000
    ("c00lkidd", "c00l", "l4g", "c00lkidd", (255,42,0), (255,176,0), (255,255,255)), // #FF2A00 #FFB000 #FFFFFF
    ("john_doe", "corrupted", "crashed", "John Doe", (255,230,0), (122,122,122), (255,0,51)), // #FFE600 #7A7A7A #FF0033
    ("1x1x1x1", "deleted", "error", "1x1x1x1", (0,255,102), (11,143,77), (255,0,0)), // #00FF66 #0B8F4D #FF0000
    ("guest666", "feasted", "starved", "Guest 666", (208,0,0), (106,4,15), (255,186,8)), // #D00000 #6A040F #FFBA08
    ("noli", "void", "decayed", "Noli", (157,78,221), (90,24,154), (224,170,255)), // #9D4EDD #5A189A #E0AAFF
    ("nosferatu", "drained", "sunlight", "Nosferatu", (164,22,26), (74,78,105), (242,233,228)), // #A4161A #4A4E69 #F2E9E4
];

impl Theme {
    pub const SYMBOL: &'static str = "꥟";

    pub fn azuretime() -> Self {
        Self { name: "azuretime", ok: "respawned", err: "despawned", desc: "Family Home", welcome: "\n  ꥟ AZURETIME\n", user_col: (122,165,214), path_col: (45,45,45), git_col: (139,38,53), sym_ok: (122,165,214), sym_err: (139,38,53) }
    }
    pub fn two_time() -> Self {
        Self { name: "two_time", ok: "respawned", err: "failed", desc: "Dark Slate Blue", welcome: "\n  ꥟ TWO TIME\n", user_col: (90,106,138), path_col: (30,42,58), git_col: (20,20,20), sym_ok: (90,106,138), sym_err: (139,38,53) }
    }
    pub fn blue() -> Self {
        Self { name: "azure", ok: "remembered", err: "forgotten", desc: "Azurewrath", welcome: "\n  ꥟ AZURE\n", user_col: (106,76,147), path_col: (10,10,10), git_col: (58,42,74), sym_ok: (106,76,147), sym_err: (200,200,200) }
    }
    pub fn spawn() -> Self {
        Self { name: "spawn", ok: "spawned", err: "no ritual", desc: "Spawn", welcome: "\n  ꥟ SPAWN\n", user_col: (224,224,224), path_col: (10,10,10), git_col: (80,80,80), sym_ok: (224,224,224), sym_err: (139,38,53) }
    }
    fn from_row(r: &Row) -> Self {
        Self { name: r.0, ok: r.1, err: r.2, desc: r.3, welcome: "", user_col: r.4, path_col: r.5, git_col: r.5, sym_ok: r.4, sym_err: r.6 }
    }
    pub fn find(n: &str) -> Option<Self> {
        let norm = |s: &str| s.to_lowercase().replace(['-', '_', ' '], "");
        let key = norm(n);
        match key.as_str() {
            "azuretime" => return Some(Self::azuretime()),
            "spawn" => return Some(Self::spawn()),
            "blue" => return Some(Self::blue()),
            _ => {}
        }
        // Accept the same character aliases as roleplay mode.
        let canon = if let Some(s) = SurvivorId::from_str(&key) {
            norm(SurvivorData::new(s).name.split(" (").next().unwrap_or(""))
        } else if let Some(k) = KillerId::from_str(&key) {
            norm(KillerData::new(k).name.split(" (").next().unwrap_or(""))
        } else {
            key
        };
        match canon.as_str() {
            "twotime" => Some(Self::two_time()),
            "azure" => Some(Self::blue()),
            c => CHARACTER_THEMES.iter().find(|r| norm(r.0) == c).map(Self::from_row),
        }
    }
    pub fn from_name(n: &str) -> Self { Self::find(n).unwrap_or_else(Self::azuretime) }
    pub fn all() -> Vec<&'static str> {
        let mut v = vec!["azuretime", "two_time", "azure", "spawn"];
        v.extend(CHARACTER_THEMES.iter().map(|r| r.0));
        v
    }
    fn git() -> Option<Git> {
        // core.fsmonitor is a command read from the repository config. Do not run it from a prompt.
        let mut cmd = Command::new("git");
        cmd.args(["-c", "core.fsmonitor=false", "--no-optional-locks", "status", "--porcelain=v2", "--branch"]);
        parse_git(&capture(&mut cmd, Duration::from_secs(1))?)
    }
    fn get_user() -> String { std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "user".to_string()) }
    fn get_host() -> String {
        if let Ok(h)=std::env::var("HOSTNAME") { if !h.is_empty() { return h.split('.').next().unwrap_or(&h).to_string(); } }
        if let Ok(out)=Command::new("hostname").output() { let s=String::from_utf8_lossy(&out.stdout).trim().to_string(); if !s.is_empty() { return s; } }
        if let Ok(s)=std::fs::read_to_string("/etc/hostname") { let t=s.trim().to_string(); if !t.is_empty() { return t; } }
        "void".to_string()
    }
    pub fn osc_title(title: &str) -> String { format!("\x1b]0;{}\x07", title) }
    pub fn title(&self, path: &str) -> String {
        if is_dumb() { return String::new(); }
        let user_host=format!("{}@{}", Self::get_user(), Self::get_host());
        let title = format!("{}:{} - {} {}", user_host, path, self.name, glyph());
        Self::osc_title(&clean(&title))
    }
    pub fn prompt(&self, path: &str, st: &Status) -> String {
        let paint = |s: &str, c: (u8,u8,u8)| s.truecolor(c.0, c.1, c.2);
        let ascii = ascii_only();
        let sym_col = if st.last == 0 { self.sym_ok } else { self.sym_err };
        let sym = glyph();
        let mut parts = Vec::new();
        if !sym.is_empty() { parts.push(format!(" {} ", paint(&sym, sym_col).bold())); }
        if st.last != 0 { parts.push(paint(&format!("[{}]", st.last), self.sym_err).bold().to_string()); }
        // SAFETY: geteuid has no preconditions and cannot fail.
        if unsafe { libc::geteuid() } == 0 { parts.push(paint("# root", self.sym_err).bold().to_string()); }
        parts.push(paint(&clean(&format!("{}@{}", Self::get_user(), Self::get_host())), self.user_col).bold().to_string());
        if ["SSH_CONNECTION", "SSH_TTY"].iter().any(|v| std::env::var_os(v).is_some()) {
            parts.push(paint("(ssh)", self.user_col).to_string());
        }
        parts.push(paint(&clean(path), self.path_col).to_string());
        if let Some(g) = Self::git() {
            let (up, down) = if ascii { ("+", "-") } else { ("\u{2191}", "\u{2193}") };
            let mut b = clean(&g.branch);
            if g.dirty { b.push('*'); }
            if g.ahead > 0 { b.push_str(&format!(" {}{}", up, g.ahead)); }
            if g.behind > 0 { b.push_str(&format!(" {}{}", down, g.behind)); }
            parts.push(paint(&format!("{{{}}}", b), self.git_col).to_string());
        }
        if st.jobs > 0 { parts.push(paint(&format!("jobs:{}", st.jobs), self.user_col).to_string()); }
        if sym.is_empty() { parts.push("$".to_string()); }
        else { parts.push(format!(" {} ", paint(&sym, sym_col).bold())); }
        format!("{} ", parts.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glyph_fallbacks() {
        assert_eq!(pick_glyph(None, false), "\u{a95f}");
        assert_eq!(pick_glyph(None, true), "*");
        assert_eq!(pick_glyph(Some(String::new()), false), "");
        assert_eq!(pick_glyph(Some("\x1b>".into()), true), "?>");
    }
    #[test]
    fn reads_git_state() {
        let g = parse_git("# branch.oid abcdef123\n# branch.head main\n# branch.ab +2 -3\n? new\n").unwrap();
        assert_eq!(g, Git { branch: "main".into(), dirty: true, ahead: 2, behind: 3 });
        assert_eq!(parse_git("# branch.oid abcdef123\n# branch.head (detached)\n").unwrap().branch, ":abcdef1");
    }
    #[test]
    fn capture_gives_up() {
        let start = Instant::now();
        assert!(capture(Command::new("sleep").arg("5"), Duration::from_millis(100)).is_none());
        assert!(start.elapsed() < Duration::from_secs(2));
    }
    #[test]
    fn every_listed_theme_resolves_to_itself() {
        for n in Theme::all() { assert_eq!(Theme::find(n).expect(n).name, n); }
    }
    #[test]
    fn every_character_has_a_theme() {
        for s in SurvivorId::all() { let n = SurvivorData::new(*s).name; assert!(Theme::find(n.split(" (").next().unwrap()).is_some(), "{n}"); }
        for k in KillerId::all() { let n = KillerData::new(*k).name; assert!(Theme::find(n.split(" (").next().unwrap()).is_some(), "{n}"); }
    }
}
