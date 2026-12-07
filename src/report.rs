use std::io::{self, IsTerminal};

pub const BLUE: &str = "\x1b[96m";
pub const GREEN: &str = "\x1b[92m";
pub const YELLOW: &str = "\x1b[93m";
pub const RED: &str = "\x1b[91m";
pub const RESET: &str = "\x1b[0m";

pub struct Reporter {
    quiet: bool,
    color: bool,
    err_color: bool,
}

impl Reporter {
    pub fn new(quiet: bool) -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some();
        Self {
            quiet,
            color: !no_color && io::stdout().is_terminal(),
            err_color: !no_color && io::stderr().is_terminal(),
        }
    }

    /// Informational message on stdout, in the same style as the original wd.
    pub fn msg(&self, color: &str, msg: &str) {
        if self.quiet {
            return;
        }
        if self.color {
            println!(" {color}*{RESET} {msg}");
        } else {
            println!(" * {msg}");
        }
    }

    /// Error message on stderr. Warp errors go here so the PowerShell wrapper
    /// does not swallow them while capturing the target path on stdout.
    pub fn err_msg(&self, color: &str, msg: &str) {
        if self.quiet {
            return;
        }
        if self.err_color {
            eprintln!(" {color}*{RESET} {msg}");
        } else {
            eprintln!(" * {msg}");
        }
    }

    /// Add colour to a fragment of a message, if colour is enabled.
    pub fn paint(&self, color: &str, text: &str) -> String {
        if self.color {
            format!("{color}{text}{RESET}")
        } else {
            text.to_string()
        }
    }

    /// Command output that is not an informational message and is not
    /// suppressed by --quiet (for example `wd path`).
    pub fn data(&self, text: &str) {
        println!("{text}");
    }

    pub fn is_quiet(&self) -> bool {
        self.quiet
    }
}
