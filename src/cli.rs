use std::path::PathBuf;

#[derive(Default)]
pub struct Cli {
    pub config: Option<PathBuf>,
    pub quiet: bool,
    pub force: bool,
    pub version: bool,
    pub positionals: Vec<String>,
}

/// Parse arguments the way wd's meta-option pass does: `--config`, `--quiet`,
/// `--version` and `--force` may appear anywhere, before or after the command.
pub fn parse(args: &[String]) -> Result<Cli, String> {
    let mut cli = Cli::default();
    let mut only_positionals = false;
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];

        if only_positionals {
            cli.positionals.push(arg.clone());
            i += 1;
            continue;
        }

        match arg.as_str() {
            "--" => only_positionals = true,
            "-c" | "--config" => {
                i += 1;
                if i >= args.len() {
                    return Err(format!("option '{arg}' requires a path"));
                }
                cli.config = Some(PathBuf::from(&args[i]));
            }
            "-q" | "--quiet" => cli.quiet = true,
            "-v" | "--version" => cli.version = true,
            "-f" | "--force" => cli.force = true,
            "-h" | "--help" => cli.positionals.push("help".to_string()),
            "-a" => cli.positionals.push("add".to_string()),
            "-r" => cli.positionals.push("rm".to_string()),
            "-l" => cli.positionals.push("list".to_string()),
            "-p" => cli.positionals.push("path".to_string()),
            "-s" => cli.positionals.push("show".to_string()),
            _ if arg.starts_with("--config=") => {
                cli.config = Some(PathBuf::from(&arg["--config=".len()..]));
            }
            _ if arg.starts_with('-') && arg.len() > 1 => {
                return Err(format!("unknown option '{arg}'"));
            }
            _ => cli.positionals.push(arg.clone()),
        }

        i += 1;
    }

    Ok(cli)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str]) -> Cli {
        parse(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn flags_can_appear_anywhere() {
        let cli = parse_strs(&["add", "foo", "--force"]);
        assert!(cli.force);
        assert_eq!(cli.positionals, vec!["add", "foo"]);
    }

    #[test]
    fn config_consumes_its_value() {
        let cli = parse_strs(&["--config", "custom.rc", "list"]);
        assert_eq!(cli.config, Some(PathBuf::from("custom.rc")));
        assert_eq!(cli.positionals, vec!["list"]);
    }

    #[test]
    fn double_dash_stops_flag_parsing() {
        let cli = parse_strs(&["--", "-weird-name"]);
        assert_eq!(cli.positionals, vec!["-weird-name"]);
    }

    #[test]
    fn missing_config_value_is_an_error() {
        let args = vec!["--config".to_string()];
        assert!(parse(&args).is_err());
    }
}
