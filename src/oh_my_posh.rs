// Optional oh-my-posh prompt. Every failure returns None, and the built-in prompt is used.
use crate::theme::{capture, is_dumb, Status};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub fn enabled() -> bool {
    let is = |k: &str, v: &str| std::env::var(k).is_ok_and(|x| x == v);
    !is_dumb() && (is("TWO_TIME_PROMPT", "oh-my-posh") || is("TWO_TIME_OH_MY_POSH", "1"))
}

/// The first variable that is set wins, even if its file is missing.
fn pick_config(own: Option<String>, posh: Option<String>, home: Option<PathBuf>) -> Option<PathBuf> {
    own.filter(|v| !v.is_empty())
        .or(posh.filter(|v| !v.is_empty()))
        .map(PathBuf::from)
        .or_else(|| home.map(|h| h.join(".config/two-time/two-time.omp.json")))
}

fn terminal_width() -> u16 {
    // SAFETY: winsize is plain data and ioctl only writes into it.
    let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
    let ok = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) } == 0;
    if ok && ws.ws_col > 0 { ws.ws_col } else { 80 }
}

/// Keeps text, newlines and color (SGR) sequences. Titles, links and cursor movement
/// are removed because rustyline cannot measure them.
fn sgr_only(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\x1b' {
            if c == '\n' || !c.is_control() { out.push(c); }
            continue;
        }
        match it.next() {
            Some('[') => {
                let mut seq = String::new();
                for c in it.by_ref() {
                    seq.push(c);
                    if ('@'..='~').contains(&c) { break; }
                }
                let params = seq.strip_suffix('m');
                if params.is_some_and(|p| p.chars().all(|c| c.is_ascii_digit() || c == ';')) {
                    out.push_str("\x1b[");
                    out.push_str(&seq);
                }
            }
            // String sequences end with BEL or ESC backslash.
            Some(']' | 'P' | '_' | '^') => {
                while let Some(c) = it.next() {
                    if c == '\x07' { break; }
                    if c == '\x1b' { it.next(); break; }
                }
            }
            _ => {}
        }
    }
    out
}

pub fn render(st: &Status) -> Option<String> {
    let config = pick_config(
        std::env::var("TWO_TIME_OH_MY_POSH_CONFIG").ok(),
        std::env::var("POSH_THEME").ok(),
        dirs::home_dir(),
    )?;
    // oh-my-posh exits 0 and draws its own prompt for a missing config, so check here.
    if !config.is_file() { return None; }
    let mut cmd = Command::new("oh-my-posh");
    cmd.args(["print", "primary", "--shell", "generic"])
        .arg("--config").arg(config)
        .arg("--pwd").arg(std::env::current_dir().ok()?)
        .arg("--terminal-width").arg(terminal_width().to_string())
        .arg("--status").arg(st.last.to_string())
        .arg("--job-count").arg(st.jobs.to_string());
    let out = sgr_only(&capture(&mut cmd, Duration::from_secs(2))?);
    // A broken config also exits 0, with this text in place of the prompt.
    (!out.trim().is_empty() && !out.contains("CONFIG PARSE ERROR")).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_precedence() {
        let home = Some(PathBuf::from("/h"));
        let s = |v: &str| Some(v.to_string());
        assert_eq!(pick_config(s("/a"), s("/b"), home.clone()), Some("/a".into()));
        assert_eq!(pick_config(None, s("/b"), home.clone()), Some("/b".into()));
        assert_eq!(pick_config(s(""), None, home), Some("/h/.config/two-time/two-time.omp.json".into()));
    }
    #[test]
    fn keeps_only_color_sequences() {
        let raw = "\x1b]0;title\x07\x1b[31mred\x1b[0m\x1b[5C\x1b]8;;u\x1b\\link\r\n> ";
        assert_eq!(sgr_only(raw), "\x1b[31mred\x1b[0mlink\n> ");
    }
}
