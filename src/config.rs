use std::collections::BTreeMap;
use std::env;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

/// Warp points, loaded from a `name:path` file (one per line).
pub struct Config {
    pub path: PathBuf,
    pub home: PathBuf,
    entries: BTreeMap<String, String>,
}

impl Config {
    pub fn load(path: PathBuf, home: PathBuf) -> io::Result<Self> {
        if !path.exists() {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(false)
                .open(&path)?;
        }

        let text = fs::read_to_string(&path)?;
        let mut entries = BTreeMap::new();

        for line in text.lines() {
            let line = line.strip_prefix('\u{feff}').unwrap_or(line);
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }

            // Split on the first colon only. Paths may contain colons (C:\...).
            if let Some((name, value)) = line.split_once(':')
                && !name.is_empty()
            {
                entries.insert(name.to_string(), value.to_string());
            }
        }

        Ok(Self {
            path,
            home,
            entries,
        })
    }

    /// Check that the config file can be written to, creating it if needed.
    pub fn ensure_writable(&self) -> io::Result<()> {
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&self.path)
            .map(|_| ())
    }

    /// Write all entries back, sorted by name (case-insensitively).
    pub fn save(&self) -> io::Result<()> {
        let mut items: Vec<(&String, &String)> = self.entries.iter().collect();
        items.sort_by(|a, b| {
            a.0.to_lowercase()
                .cmp(&b.0.to_lowercase())
                .then_with(|| a.0.cmp(b.0))
        });

        let mut out = String::new();
        for (name, value) in items {
            out.push_str(name);
            out.push(':');
            out.push_str(value);
            out.push('\n');
        }

        fs::write(&self.path, out)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }

    pub fn set(&mut self, name: String, value: String) {
        self.entries.insert(name, value);
    }

    pub fn remove(&mut self, name: &str) -> bool {
        self.entries.remove(name).is_some()
    }

    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&str, &str) -> bool,
    {
        self.entries.retain(|name, value| f(name, value));
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &String)> {
        self.entries.iter()
    }
}

pub fn home_dir() -> Option<PathBuf> {
    for key in ["USERPROFILE", "HOME"] {
        if let Some(value) = env::var_os(key)
            && !value.is_empty()
        {
            return Some(PathBuf::from(value));
        }
    }

    let drive = env::var_os("HOMEDRIVE")?;
    let rest = env::var_os("HOMEPATH")?;
    let mut home = drive;
    home.push(rest);
    Some(PathBuf::from(home))
}

/// Path as a string, without the Windows `\\?\` verbatim prefix.
pub fn path_str(path: &Path) -> String {
    let text = path.to_string_lossy();
    strip_verbatim(&text).to_string()
}

fn strip_verbatim(text: &str) -> &str {
    text.strip_prefix(r"\\?\").unwrap_or(text)
}

fn is_separator(byte: u8) -> bool {
    byte == b'\\' || byte == b'/'
}

/// Replace a leading home directory with `~`, matching wd's storage format.
pub fn collapse_home(path: &str, home: &str) -> String {
    let path = strip_verbatim(path);
    let home = strip_verbatim(home).trim_end_matches(['\\', '/']);

    if home.is_empty() {
        return path.to_string();
    }

    if path.eq_ignore_ascii_case(home) {
        return "~".to_string();
    }

    let path_bytes = path.as_bytes();
    let home_bytes = home.as_bytes();

    if path_bytes.len() > home_bytes.len()
        && path_bytes[..home_bytes.len()].eq_ignore_ascii_case(home_bytes)
        && is_separator(path_bytes[home_bytes.len()])
    {
        return format!("~{}", &path[home_bytes.len()..]);
    }

    path.to_string()
}

/// Expand a stored leading `~` back to the home directory.
pub fn expand_home(value: &str, home: &Path) -> PathBuf {
    if value == "~" {
        return home.to_path_buf();
    }

    let bytes = value.as_bytes();
    if bytes.len() >= 2 && bytes[0] == b'~' && is_separator(bytes[1]) {
        return home.join(&value[2..]);
    }

    PathBuf::from(value)
}

/// Normalised form for comparing paths on Windows (separators, case, prefix).
pub fn norm_for_compare(value: &str) -> String {
    let value = strip_verbatim(value).replace('/', "\\");
    let value = value.trim_end_matches('\\');

    if value.is_empty() {
        "\\".to_string()
    } else {
        value.to_ascii_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_windows_drive_paths() {
        let line = "work:C:\\Users\\me\\src\\work";
        let (name, value) = line.split_once(':').unwrap();
        assert_eq!(name, "work");
        assert_eq!(value, r"C:\Users\me\src\work");
    }

    #[test]
    fn collapses_and_expands_home() {
        let home = r"C:\Users\me";

        assert_eq!(collapse_home(r"C:\Users\me", home), "~");
        assert_eq!(collapse_home(r"C:\Users\me\dev\wd", home), r"~\dev\wd");
        assert_eq!(collapse_home(r"c:\users\ME\dev", home), r"~\dev");
        assert_eq!(collapse_home(r"D:\elsewhere", home), r"D:\elsewhere");

        assert_eq!(
            expand_home(r"~\dev\wd", Path::new(home)),
            PathBuf::from(r"C:\Users\me\dev\wd")
        );
        assert_eq!(
            expand_home(r"D:\elsewhere", Path::new(home)),
            PathBuf::from(r"D:\elsewhere")
        );
    }

    #[test]
    fn compares_paths_case_insensitively() {
        assert_eq!(
            norm_for_compare(r"C:/Users/Me/Dev/"),
            norm_for_compare(r"c:\users\me\dev")
        );
        assert_eq!(
            norm_for_compare(r"\\?\C:\Users\Me"),
            norm_for_compare(r"c:\users\me")
        );
    }

    #[test]
    fn loads_values_containing_colons() {
        let dir = env::temp_dir().join(format!("wd-config-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("warprc");
        fs::write(&file, "work:C:\\src\\work\n\r\nbad line\ntilde:~/dev\n").unwrap();

        let config = Config::load(file.clone(), PathBuf::from(r"C:\Users\me")).unwrap();
        assert_eq!(config.get("work"), Some(r"C:\src\work"));
        assert_eq!(config.get("tilde"), Some("~/dev"));
        assert_eq!(config.get("bad line"), None);

        let _ = fs::remove_dir_all(&dir);
    }
}
