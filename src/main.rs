// MIT - Azuretime Developers (originally TwoTimeMilestone4) - reads ~/.zshrc + shared config
mod theme;
mod rp;
use theme::Theme;
use colored::Colorize;
use rustyline::{error::ReadlineError, DefaultEditor};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::{env, process::Command};

fn get_theme() -> Theme {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 3 && args[1] == "theme" {
        let Some(t) = Theme::find(&args[2]) else {
            eprintln!("  ꥟ unknown theme: {} (see two-time --list-themes)", args[2]);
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

fn display_path() -> String {
    let cwd = env::current_dir().unwrap_or_default();
    let home = dirs::home_dir().unwrap_or_default();
    let s = cwd.to_string_lossy().to_string();
    let h = home.to_string_lossy().to_string();
    if s.starts_with(&h) { s.replacen(&h, "~", 1) } else { s }
}

extern "C" fn ignore_signal(_: libc::c_int) {}

/// Runs a foreground command. Ctrl-C and Ctrl-\\ reach the command, not the shell.
/// A caught signal (unlike an ignored one) goes back to its default on exec.
fn run_foreground(cmd: &mut Command) -> std::io::Result<i32> {
    let handler = ignore_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: the handler does nothing, so it is async-signal-safe.
    let old = unsafe { (libc::signal(libc::SIGINT, handler), libc::signal(libc::SIGQUIT, handler)) };
    let status = cmd.status();
    // SAFETY: restores the dispositions returned above.
    unsafe {
        libc::signal(libc::SIGINT, old.0);
        libc::signal(libc::SIGQUIT, old.1);
    }
    status.map(|s| s.code().unwrap_or_else(|| 128 + s.signal().unwrap_or(0)))
}

fn main() -> rustyline::Result<()> {
    let args: Vec<String> = env::args().collect();
    // scp, "ssh host command" and su -c run commands through the login shell.
    // two-time is not a POSIX shell, so /bin/sh does that job.
    if args.get(1).is_some_and(|a| a == "-c") {
        let err = Command::new("/bin/sh").args(&args[1..]).exec();
        eprintln!("two-time: /bin/sh: {}", err);
        std::process::exit(127);
    }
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

    let mut th = get_theme();
    println!("{}", format!("\n  ꥟ {}\n", th.name.to_uppercase()).truecolor(th.user_col.0, th.user_col.1, th.user_col.2).bold());
    println!("  ꥟ Type '{}' for Forsaken Roleplay (Killer vs Survivor) | https://forsaken.wiki\n", "rp".bold().cyan());

    let mut rl = DefaultEditor::new()?;
    let mut last = 0;
    loop {
        let cur_path = display_path();
        // Print OSC title separately - not part of prompt, so cursor not broken
        print!("{}", th.title(&cur_path));
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let prompt = th.prompt(&cur_path, last);
        match rl.readline(&prompt) {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() { continue; }
                let _ = rl.add_history_entry(line);
                let p = match shlex::split(line) { Some(v) => v, None => { last = 1; continue; } };
                if p.is_empty() { continue; }
                match p[0].as_str() {
                    "exit" | "quit" => break,
                    "cd" => {
                        let tgt = if p.len() > 1 { p[1].clone() } else { dirs::home_dir().unwrap().to_string_lossy().to_string() };
                        if env::set_current_dir(&tgt).is_err() { eprintln!("  ꥟ cd: no such dir"); last = 1; } else { last = 0; }
                    }
                    "clear" | "respawn" | "spawn" | "c" => {
                        print!("\x1b[2J\x1b[1;1H");
                        println!("  ꥟ {}", th.ok);
                        last = 0;
                    }
                    "rp" | "roleplay" | "forsaken" => {
                        // A child process, so Ctrl-C ends the roleplay and not the shell.
                        let mut cmd = Command::new(env::current_exe()?);
                        cmd.args(&p).env("TWO_TIME_THEME", th.name);
                        last = run_foreground(&mut cmd).unwrap_or(1);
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
                            None => { eprintln!("  ꥟ themes: {}", Theme::all().join(", ")); last = 1; }
                        }
                    }
                    "help" => {
                        println!("  ꥟ Two-Time Builtin Commands:");
                        println!("     rp / roleplay / forsaken - Enter TUI Forsaken Roleplay (Killer & Survivor RP)");
                        println!("       • rp 2v12              - Double Trouble: two killers");
                        println!("       • rp quick             - Quick start Two Time vs Azure lore clash");
                        println!("       • rp codex             - Full November 2026 Forsaken roster & map codex");
                        println!("       • rp help              - View roleplay argument options");
                        println!("     cd [dir]                - Change directory");
                        println!("     clear / respawn / spawn - Clear screen");
                        println!("     theme <name>            - Change theme (every Forsaken character + azuretime, spawn)");
                        println!("     exit / quit             - Exit shell");
                        last = 0;
                    }
                    _ => {
                        match run_foreground(Command::new(&p[0]).args(&p[1..])) {
                            Ok(code) => last = code,
                            Err(_) => { eprintln!("  ꥟ not found: {}", p[0]); last = 127; }
                        }
                    }
                }
            }
            // Ctrl-C drops the current line; Ctrl-D leaves the shell.
            Err(ReadlineError::Interrupted) => last = 130,
            Err(_) => break,
        }
    }
    println!("  ꥟ despawned.");
    Ok(())
}
