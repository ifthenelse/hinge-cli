//! Tiny terminal helpers: coloured result lines and the capture progress bar. Pure functions take their
//! flags as arguments so they can be tested; only `Fmt::stdout`/`Fmt::stderr` read the environment.
use std::io::IsTerminal;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Ok,
    Err,
    Warn,
}

/// `tty`: show icons (otherwise ASCII `OK`/`ERROR`/`WARN`). `color`: tty and `NO_COLOR` unset.
#[derive(Clone, Copy)]
pub struct Fmt {
    pub tty: bool,
    pub color: bool,
}

impl Fmt {
    fn new(tty: bool) -> Self {
        Fmt {
            tty,
            color: tty && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()),
        }
    }
    pub fn stdout() -> Self {
        Self::new(std::io::stdout().is_terminal())
    }
    pub fn stderr() -> Self {
        Self::new(std::io::stderr().is_terminal())
    }
}

pub fn line(kind: Kind, msg: &str, f: Fmt) -> String {
    let (icon, word, code) = match kind {
        Kind::Ok => ("✔", "OK", "32"),
        Kind::Err => ("✘", "ERROR", "31"),
        Kind::Warn => ("⚠", "WARN", "33"),
    };
    match (f.tty, f.color) {
        (true, true) => format!("\x1b[{code}m{icon}\x1b[0m {msg}"),
        (true, false) => format!("{icon} {msg}"),
        _ => format!("{word}: {msg}"),
    }
}

pub fn mmss(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

pub fn bar(elapsed: u64, total: u64, width: usize) -> String {
    let filled = if total == 0 {
        width
    } else {
        ((elapsed.min(total) as usize) * width) / total as usize
    };
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

pub const SPINNER: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

/// e.g. `⠋ [██████░░░░░░░░░░] 1:12 elapsed, 3:48 left`
pub fn progress(frame: usize, elapsed: u64, total: u64, width: usize) -> String {
    format!(
        "{} [{}] {} elapsed, {} left",
        SPINNER[frame % SPINNER.len()],
        bar(elapsed, total, width),
        mmss(elapsed),
        mmss(total.saturating_sub(elapsed))
    )
}

/// Clears the current line (used to erase the progress line).
pub const ERASE: &str = "\r\x1b[2K";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_fills_proportionally() {
        assert_eq!(bar(0, 300, 16), "░".repeat(16));
        assert_eq!(
            bar(72, 300, 16),
            format!("{}{}", "█".repeat(3), "░".repeat(13))
        );
        assert_eq!(bar(999, 300, 16), "█".repeat(16));
        assert_eq!(bar(5, 0, 4), "████");
    }

    #[test]
    fn progress_line_shows_elapsed_and_left() {
        let p = progress(0, 72, 300, 16);
        assert!(p.starts_with("⠋ ["));
        assert!(p.ends_with("] 1:12 elapsed, 3:48 left"), "{p}");
        assert!(progress(10, 400, 300, 4).ends_with("6:40 elapsed, 0:00 left"));
    }

    #[test]
    fn lines_by_mode() {
        let c = Fmt {
            tty: true,
            color: true,
        };
        assert_eq!(line(Kind::Ok, "x", c), "\x1b[32m✔\x1b[0m x");
        assert_eq!(line(Kind::Err, "x", c), "\x1b[31m✘\x1b[0m x");
        assert_eq!(line(Kind::Warn, "x", c), "\x1b[33m⚠\x1b[0m x");
        let nc = Fmt {
            tty: true,
            color: false,
        };
        assert_eq!(line(Kind::Ok, "x", nc), "✔ x");
        let plain = Fmt {
            tty: false,
            color: false,
        };
        assert_eq!(line(Kind::Ok, "x", plain), "OK: x");
        assert_eq!(line(Kind::Err, "x", plain), "ERROR: x");
        assert_eq!(line(Kind::Warn, "x", plain), "WARN: x");
    }
}
