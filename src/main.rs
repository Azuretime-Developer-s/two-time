// MIT - Azuretime Developers (originally TwoTimeMilestone4) - reads ~/.zshrc + shared config
mod theme;
mod rp;
mod oh_my_posh;
use theme::{clean, glyph, Status, Theme};
use colored::Colorize;
use rustyline::{error::ReadlineError, DefaultEditor};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::env;

fn get_theme() -> Theme {
    let args: Vec<String> = env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    if args.len() >= 3 && args[1] == "theme" {
        let Some(t) = Theme::find(&args[2]) else {
            eprintln!("  {} unknown theme: {} (see two-time --list-themes)", glyph(), args[2]);
            return Theme::azuretime();
        };
        if let Some(h) = dirs::home_dir() {
            let d = h.join(".config/two-time");
            let _ = std::fs::create_dir_all(&d);
            let _ = std::fs::write(d.join("theme"), args[2].trim());
            let _ = std::fs::write(d.join("config"), format!("theme={}\n", args[2].trim()));
        }
        return t;
    }
    if let Some(i) = args.iter().position(|a| a == "--theme") {
        if let Some(n) = args.get(i + 1) { return Theme::from_name(n); }
    }
    if let Ok(v) = env::var("TWO_TIME_THEME") { return Theme::from_name(&v); }
    if let Some(home) = dirs::home_dir() {
        let zshrc = home.join(".zshrc");
        if let Ok(content) = std::fs::read_to_string(&zshrc) {
            for line in content.lines() {
                let l = line.trim();
                if l.starts_with("export TWO_TIME_THEME") || l.starts_with("TWO_TIME_THEME=") {
                    if let Some(val) = l.split('=').nth(1) {
                        let clean = val.trim().trim_matches(|c| c == '"' || c == '\'').trim();
                        if !clean.is_empty() { return Theme::from_name(clean); }
                    }
                }
            }
        }
        if let Ok(c) = std::fs::read_to_string(home.join(".config/two-time/config")) {
            for line in c.lines() {
                if line.trim_start().starts_with("theme=") {
                    let v = line.split('=').nth(1).unwrap_or("azuretime").trim().trim_matches('"');
                    return Theme::from_name(v);
                }
            }
        }
        if let Ok(c) = std::fs::read_to_string(home.join(".config/two-time/theme")) {
            return Theme::from_name(c.trim());
        }
    }
    Theme::azuretime()
}

fn shorten_home(cwd: &Path, home: &Path) -> String {
    // strip_prefix matches whole components: /home/bob does not shorten /home/bob2.
    match cwd.strip_prefix(home) {
        Ok(rest) if home != Path::new("/") => {
            if rest.as_os_str().is_empty() { "~".to_string() } else { format!("~/{}", rest.display()) }
        }
        _ => cwd.display().to_string(),
    }
}

fn display_path() -> String {
    shorten_home(&env::current_dir().unwrap_or_default(), &dirs::home_dir().unwrap_or_default())
}

extern "C" fn ignore_signal(_: libc::c_int) {}

/// Keeps Ctrl-C and Ctrl-\\ from killing the shell at any moment, including while the
/// prompt is being built. A caught signal goes back to its default in child programs.
fn survive_interrupts() {
    let handler = ignore_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: the handler does nothing, so it is async-signal-safe.
    unsafe {
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGQUIT, handler);
    }
}

fn run_foreground(cmd: &mut Command) -> std::io::Result<i32> {
    cmd.status().map(|s| s.code().unwrap_or_else(|| 128 + s.signal().unwrap_or(0)))
}

/// `command &`: its own process group, so Ctrl-C at the prompt does not reach it.
fn run_background(argv: &[String]) -> std::io::Result<Child> {
    Command::new(&argv[0]).args(&argv[1..]).stdin(Stdio::null()).process_group(0).spawn()
}

/// Returns the command without a trailing `&`. `&&` and `\\&` are left alone.
fn split_background(line: &str) -> Option<&str> {
    let rest = line.strip_suffix('&')?;
    (!rest.ends_with(['&', '\\']) && !rest.trim().is_empty()).then_some(rest)
}

/// True for `-c`, `-lc`, `-l -c` and similar.
fn wants_command(args: &[std::ffi::OsString]) -> bool {
    args.iter()
        .map(|a| a.to_string_lossy())
        .take_while(|a| a.starts_with('-') && !a.starts_with("--"))
        .any(|a| a.contains('c'))
}

fn main() -> rustyline::Result<()> {
    // scp, "ssh host command" and su -c run commands through the login shell.
    // two-time is not a POSIX shell, so /bin/sh does that job. args_os keeps
    // file names that are not UTF-8.
    let raw: Vec<_> = env::args_os().skip(1).collect();
    if wants_command(&raw) {
        let err = Command::new("/bin/sh").args(&raw).exec();
        eprintln!("two-time: /bin/sh: {}", err);
        std::process::exit(127);
    }
    let args: Vec<String> = env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    if args.get(1).is_some_and(|a| a == "--version" || a == "-V") {
        println!("two-time {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if theme::is_dumb() { colored::control::set_override(false); }
    if args.contains(&"--list-themes".to_string()) {
        for t in Theme::all() { println!("{}", t); }
        return Ok(());
    }

    // Direct CLI entry to Forsaken TUI Roleplay
    if args.iter().any(|a| a == "rp" || a == "--rp" || a == "roleplay" || a == "--roleplay" || a == "forsaken") {
        let th = get_theme();
        let sub_args: Vec<String> = args.iter().skip(1).cloned().collect();
        rp::handle_cli_rp_args(&sub_args, &th);
        return Ok(());
    }

    survive_interrupts();
    let mut th = get_theme();
    let g = glyph();
    println!("{}", format!("\n  {} {}\n", g, th.name.to_uppercase()).truecolor(th.user_col.0, th.user_col.1, th.user_col.2).bold());
    println!("  {} Type '{}' for Forsaken Roleplay (Killer vs Survivor) | https://forsaken.wiki\n", g, "rp".bold().cyan());

    let mut rl = DefaultEditor::new()?;
    let mut last = 0;
    let mut jobs: Vec<Child> = Vec::new();
    loop {
        let cur_path = display_path();
        // Print OSC title separately - not part of prompt, so cursor not broken
        print!("{}", th.title(&cur_path));
        use std::io::Write;
        let _ = std::io::stdout().flush();
        jobs.retain_mut(|j| matches!(j.try_wait(), Ok(None)));
        let st = Status { last, jobs: jobs.len() };
        let prompt = oh_my_posh::enabled()
            .then(|| oh_my_posh::render(&st))
            .flatten()
            .unwrap_or_else(|| th.prompt(&cur_path, &st));
        match rl.readline(&prompt) {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() { continue; }
                let _ = rl.add_history_entry(line);
                if let Some(argv) = split_background(line).and_then(shlex::split).filter(|a| !a.is_empty()) {
                    match run_background(&argv) {
                        Ok(child) => { println!("  {} [{}] {}", g, jobs.len() + 1, child.id()); jobs.push(child); last = 0; }
                        Err(_) => { eprintln!("  {} not found: {}", g, clean(&argv[0])); last = 127; }
                    }
                    continue;
                }
                let p = match shlex::split(line) { Some(v) => v, None => { last = 1; continue; } };
                if p.is_empty() { continue; }
                match p[0].as_str() {
                    "exit" | "quit" => break,
                    "cd" => {
                        let tgt = if p.len() > 1 { p[1].clone() } else { dirs::home_dir().map_or_else(|| "/".to_string(), |h| h.to_string_lossy().into_owned()) };
                        if env::set_current_dir(&tgt).is_err() { eprintln!("  {} cd: no such dir", g); last = 1; } else { last = 0; }
                    }
                    "clear" | "respawn" | "spawn" | "c" => {
                        print!("\x1b[2J\x1b[1;1H");
                        println!("  {} {}", g, th.ok);
                        last = 0;
                    }
                    "rp" | "roleplay" | "forsaken" => {
                        // A child process, so Ctrl-C ends the roleplay and not the shell.
                        last = env::current_exe()
                            .and_then(|exe| run_foreground(Command::new(exe).args(&p).env("TWO_TIME_THEME", th.name)))
                            .unwrap_or(1);
                    }
                    "theme" => {
                        match p.get(1).and_then(|n| Theme::find(n)) {
                            Some(t) => {
                                if let Some(h) = dirs::home_dir() {
                                    let d = h.join(".config/two-time");
                                    let _ = std::fs::create_dir_all(&d);
                                    let _ = std::fs::write(d.join("theme"), t.name);
                                    let _ = std::fs::write(d.join("config"), format!("theme={}\n", t.name));
                                }
                                th = t;
                                last = 0;
                            }
                            None => { eprintln!("  {} themes: {}", g, Theme::all().join(", ")); last = 1; }
                        }
                    }
                    "help" => {
                        println!("  {} Two-Time Builtin Commands:", g);
                        println!("     rp / roleplay / forsaken - Enter TUI Forsaken Roleplay (Killer & Survivor RP)");
                        println!("       • rp 2v12              - Double Trouble: two killers");
                        println!("       • rp quick             - Quick start Two Time vs Azure lore clash");
                        println!("       • rp codex             - Full November 2026 Forsaken roster & map codex");
                        println!("       • rp help              - View roleplay argument options");
                        println!("     cd [dir]                - Change directory");
                        println!("     clear / respawn / spawn - Clear screen");
                        println!("     theme <name>            - Change theme (every Forsaken character + azuretime, spawn)");
                        println!("     exit / quit             - Exit shell");
                        println!("     command &               - Run in the background (no fg/bg)");
                        last = 0;
                    }
                    _ => {
                        match run_foreground(Command::new(&p[0]).args(&p[1..])) {
                            Ok(code) => last = code,
                            Err(_) => { eprintln!("  {} not found: {}", g, clean(&p[0])); last = 127; }
                        }
                    }
                }
            }
            // Ctrl-C drops the current line; Ctrl-D leaves the shell.
            Err(ReadlineError::Interrupted) => last = 130,
            Err(_) => break,
        }
    }
    println!("  {} despawned.", g);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn home_is_shortened_by_component() {
        let home = Path::new("/home/bob");
        assert_eq!(shorten_home(Path::new("/home/bob/src"), home), "~/src");
        assert_eq!(shorten_home(home, home), "~");
        assert_eq!(shorten_home(Path::new("/home/bob2"), home), "/home/bob2");
        assert_eq!(shorten_home(Path::new("/etc"), Path::new("/")), "/etc");
    }
    #[test]
    fn background_marker() {
        assert_eq!(split_background("sleep 5&"), Some("sleep 5"));
        assert_eq!(split_background("a &&"), None);
        assert_eq!(split_background("echo \\&"), None);
        assert_eq!(split_background("echo '&'"), None);
    }
}
