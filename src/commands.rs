use std::collections::BTreeSet;
use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::cli::Cli;
use crate::config::{Config, collapse_home, expand_home, home_dir, norm_for_compare, path_str};
use crate::report::{BLUE, GREEN, RED, Reporter, YELLOW};

/// Names that cannot be used for a warp point because they are wd commands.
const RESERVED_NAMES: &[&str] = &[
    "add", "addcd", "browse", "clean", "export", "help", "list", "ls", "open", "path", "rm",
    "remove", "show", "version", "warp",
];

pub fn usage() -> &'static str {
    r#"Usage: wd [command] [point]

Commands:
    <point>              Warps to the directory specified by the warp point
    add <point>          Adds the current working directory to your warp points
    add                  Adds the current working directory to your warp points with the current directory's name
    rm <point>           Removes the given warp point
    rm                   Removes the warp point for the current directory's name
    show <point>         Print path to given warp point
    show                 Print warp points to current directory
    list                 Print all stored warp points
    path <point>         Show the path to given warp point
    clean                Remove points warping to nonexistent directories (will prompt unless --force is used)

    -v | --version  Print version
    -c | --config   Specify config file (default ~/.warprc)
    -q | --quiet    Suppress all output
    -f | --force    Allows overwriting without warning (for add & clean)

    help            Show this extremely helpful text

Warp points are stored in %USERPROFILE%\.warprc by default. Set WD_CONFIG to change it.
Use the wd.ps1 wrapper (installed next to wd.exe) to warp from PowerShell.
"#
}

pub fn run(cli: Cli) -> ExitCode {
    let reporter = Reporter::new(cli.quiet);

    if cli.version {
        print_version();
        if cli.positionals.is_empty() {
            return ExitCode::SUCCESS;
        }
    }

    let Some(command) = cli.positionals.first() else {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    };
    let command = command.to_ascii_lowercase();

    match command.as_str() {
        "help" => {
            print!("{}", usage());
            return ExitCode::SUCCESS;
        }
        "version" => {
            print_version();
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    let Some(home) = home_dir() else {
        reporter.msg(
            RED,
            "Could not determine your home directory (set USERPROFILE or HOME)",
        );
        return fail();
    };

    let config_path = cli
        .config
        .clone()
        .or_else(|| {
            env::var_os("WD_CONFIG")
                .filter(|value| !value.is_empty())
                .map(std::path::PathBuf::from)
        })
        .unwrap_or_else(|| home.join(".warprc"));

    let mut config = match Config::load(config_path, home) {
        Ok(config) => config,
        Err(err) => {
            reporter.msg(RED, &format!("Could not open the config file: {err}"));
            return fail();
        }
    };

    match command.as_str() {
        "add" => add(&mut config, &reporter, &cli),
        "rm" | "remove" => remove(&mut config, &reporter, &cli),
        "list" => list(&config, &reporter),
        "show" => show(&config, &reporter, &cli),
        "path" => show_path(&config, &reporter, &cli),
        "clean" => clean(&mut config, &reporter, &cli),
        "warp" | "__warp" => {
            let point = cli.positionals.get(1);
            let sub = cli.positionals.get(2);
            warp(
                &config,
                &reporter,
                point.map(String::as_str),
                sub.map(String::as_str),
            )
        }
        _ => warp(
            &config,
            &reporter,
            Some(&cli.positionals[0]),
            cli.positionals.get(1).map(String::as_str),
        ),
    }
}

fn print_version() {
    println!("wd version {}", env!("CARGO_PKG_VERSION"));
}

fn fail() -> ExitCode {
    ExitCode::from(1)
}

fn current_dir(reporter: &Reporter) -> Option<std::path::PathBuf> {
    match env::current_dir() {
        Ok(dir) => Some(dir),
        Err(err) => {
            reporter.msg(RED, &format!("Could not read the current directory: {err}"));
            None
        }
    }
}

fn default_name(dir: &Path) -> Option<String> {
    dir.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Warp point cannot be empty".to_string());
    }
    if name.chars().all(|ch| ch == '.') {
        return Err("Warp point cannot be just dots".to_string());
    }
    if name.chars().any(char::is_whitespace) {
        return Err("Warp point should not contain whitespace".to_string());
    }
    if name.contains(':') || name.contains('/') || name.contains('\\') {
        return Err("Warp point contains illegal character (:/)".to_string());
    }
    if RESERVED_NAMES
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(name))
    {
        return Err(
            "Warp point name cannot be a wd command (see wd help for a full list)".to_string(),
        );
    }
    Ok(())
}

fn add(config: &mut Config, reporter: &Reporter, cli: &Cli) -> ExitCode {
    let Some(cwd) = current_dir(reporter) else {
        return fail();
    };

    let name = match cli.positionals.get(1) {
        Some(name) => name.clone(),
        None => match default_name(&cwd) {
            Some(name) => name,
            None => {
                reporter.msg(RED, "Could not determine the current directory's name");
                return fail();
            }
        },
    };

    if let Err(err) = validate_name(&name) {
        reporter.msg(RED, &err);
        return fail();
    }

    if let Err(err) = config.ensure_writable() {
        reporter.msg(
            RED,
            &format!("'{}' is not writeable ({err}).", config.path.display()),
        );
        return fail();
    }

    if config.get(&name).is_some() && !cli.force {
        reporter.msg(
            YELLOW,
            &format!("Warp point '{name}' already exists. Use 'add --force' to overwrite."),
        );
        return fail();
    }

    let value = collapse_home(&path_str(&cwd), &path_str(&config.home));
    config.set(name, value);

    if let Err(err) = config.save() {
        reporter.msg(
            RED,
            &format!("Could not write '{}': {err}", config.path.display()),
        );
        return fail();
    }

    reporter.msg(GREEN, "Warp point added");
    ExitCode::SUCCESS
}

fn remove(config: &mut Config, reporter: &Reporter, cli: &Cli) -> ExitCode {
    let names: Vec<String> = if cli.positionals.len() > 1 {
        cli.positionals[1..].to_vec()
    } else {
        let Some(cwd) = current_dir(reporter) else {
            return fail();
        };
        match default_name(&cwd) {
            Some(name) => vec![name],
            None => {
                reporter.msg(RED, "Could not determine the current directory's name");
                return fail();
            }
        }
    };

    if let Err(err) = config.ensure_writable() {
        reporter.msg(
            RED,
            &format!("'{}' is not writeable ({err}).", config.path.display()),
        );
        return fail();
    }

    let mut status = ExitCode::SUCCESS;
    let mut changed = false;

    for name in names {
        if config.remove(&name) {
            changed = true;
            reporter.msg(GREEN, "Warp point removed");
        } else {
            reporter.msg(RED, "Warp point was not found");
            status = fail();
        }
    }

    if changed && let Err(err) = config.save() {
        reporter.msg(
            RED,
            &format!("Could not write '{}': {err}", config.path.display()),
        );
        return fail();
    }

    status
}

fn list(config: &Config, reporter: &Reporter) -> ExitCode {
    reporter.msg(BLUE, "All warp points:");

    if reporter.is_quiet() {
        return ExitCode::SUCCESS;
    }

    let max_width = config
        .iter()
        .map(|(name, _)| name.chars().count())
        .max()
        .unwrap_or(0);

    for (name, value) in config.iter() {
        println!("{name:>max_width$}  ->  {value}");
    }

    ExitCode::SUCCESS
}

fn show(config: &Config, reporter: &Reporter, cli: &Cli) -> ExitCode {
    if let Some(name) = cli.positionals.get(1) {
        match config.get(name) {
            Some(value) => {
                let painted = reporter.paint(GREEN, name);
                reporter.msg(GREEN, &format!("Warp point: {painted} -> {value}"));
            }
            None => reporter.msg(BLUE, &format!("No warp point named {name}")),
        }
        return ExitCode::SUCCESS;
    }

    let Some(cwd) = current_dir(reporter) else {
        return fail();
    };

    let cwd_text = path_str(&cwd);
    let cwd_display = collapse_home(&cwd_text, &path_str(&config.home));
    let cwd_normalised = norm_for_compare(&cwd_text);

    let mut matches: Vec<String> = config
        .iter()
        .filter(|(_, value)| {
            let expanded = expand_home(value, &config.home);
            norm_for_compare(&path_str(&expanded)) == cwd_normalised
        })
        .map(|(name, _)| name.clone())
        .collect();
    matches.sort();

    if matches.is_empty() {
        reporter.msg(YELLOW, &format!("No warp point to {cwd_display}"));
    } else {
        let names = matches.join(" ");
        let painted = reporter.paint(GREEN, &names);
        reporter.msg(
            BLUE,
            &format!(
                "{} warp point(s) to current directory: {painted}",
                matches.len()
            ),
        );
    }

    ExitCode::SUCCESS
}

fn show_path(config: &Config, reporter: &Reporter, cli: &Cli) -> ExitCode {
    let Some(name) = cli.positionals.get(1) else {
        reporter.msg(RED, "You must enter a warp point");
        return fail();
    };

    match config.get(name) {
        Some(value) => {
            reporter.data(&expand_home(value, &config.home).display().to_string());
            ExitCode::SUCCESS
        }
        None => {
            reporter.msg(RED, &format!("Unknown warp point '{name}'"));
            fail()
        }
    }
}

fn clean(config: &mut Config, reporter: &Reporter, cli: &Cli) -> ExitCode {
    if let Err(err) = config.ensure_writable() {
        reporter.msg(
            RED,
            &format!("'{}' is not writeable ({err}).", config.path.display()),
        );
        return fail();
    }

    let mut keep = BTreeSet::new();
    let mut count = 0;

    for (name, value) in config.iter() {
        let path = expand_home(value, &config.home);
        if path.is_dir() {
            keep.insert(name.clone());
        } else {
            reporter.msg(YELLOW, &format!("Nonexistent directory: {name} -> {value}"));
            count += 1;
        }
    }

    if count == 0 {
        reporter.msg(BLUE, "No warp points to clean, carry on!");
        return ExitCode::SUCCESS;
    }

    if !cli.force && !confirm(&format!("Removing {count} warp points. Continue? (y/n)")) {
        reporter.msg(BLUE, "Cleanup aborted");
        return ExitCode::SUCCESS;
    }

    config.retain(|name, _| keep.contains(name));

    if let Err(err) = config.save() {
        reporter.msg(
            RED,
            &format!("Could not write '{}': {err}", config.path.display()),
        );
        return fail();
    }

    reporter.msg(
        GREEN,
        &format!("Cleanup complete. {count} warp point(s) removed"),
    );
    ExitCode::SUCCESS
}

fn confirm(question: &str) -> bool {
    loop {
        print!("{question} ");
        let _ = io::stdout().flush();

        let mut answer = String::new();
        if io::stdin().read_line(&mut answer).unwrap_or(0) == 0 {
            return false;
        }

        match answer.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Please provide a valid answer (y or n)"),
        }
    }
}

fn warp(config: &Config, reporter: &Reporter, point: Option<&str>, sub: Option<&str>) -> ExitCode {
    let Some(name) = point else {
        reporter.err_msg(RED, "You must enter a warp point");
        return fail();
    };

    let Some(value) = config.get(name) else {
        reporter.err_msg(RED, &format!("Unknown warp point '{name}'"));
        return fail();
    };

    let mut target = expand_home(value, &config.home);
    if let Some(sub) = sub
        && !sub.is_empty()
    {
        target.push(sub);
    }

    if !target.is_dir() {
        reporter.err_msg(RED, &format!("No such directory: {}", target.display()));
        return fail();
    }

    // The PowerShell wrapper captures this line and passes it to Set-Location.
    reporter.data(&target.display().to_string());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_names() {
        assert!(validate_name("work").is_ok());
        assert!(validate_name("my-point_2").is_ok());

        assert!(validate_name("..").is_err());
        assert!(validate_name("has space").is_err());
        assert!(validate_name("has:colon").is_err());
        assert!(validate_name("has/slash").is_err());
        assert!(validate_name("has\\slash").is_err());
        assert!(validate_name("list").is_err());
        assert!(validate_name("ADD").is_err());
    }
}
