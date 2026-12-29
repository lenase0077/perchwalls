//! Command-line argument parsing following rustyfiles' add-on contract.
//! Unknown arguments are ignored silently so future rustyfiles versions can pass more.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub theme: Option<String>,
    pub lang: Option<String>,
    pub uninstall: bool,
    pub daily: bool,
}

impl Args {
    pub fn parse<I: IntoIterator<Item = String>>(iter: I) -> Args {
        let mut out = Args::default();
        let mut it = iter.into_iter();
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--uninstall" => out.uninstall = true,
                "--daily" => out.daily = true,
                "--theme" => {
                    if let Some(v) = it.next() {
                        out.theme = Some(v);
                    }
                }
                "--lang" => {
                    if let Some(v) = it.next() {
                        out.lang = Some(v);
                    }
                }
                s if s.starts_with("--theme=") => {
                    out.theme = Some(s.trim_start_matches("--theme=").to_string());
                }
                s if s.starts_with("--lang=") => {
                    out.lang = Some(s.trim_start_matches("--lang=").to_string());
                }
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_flags_and_ignores_unknown() {
        let args = Args::parse(vec![
            "--theme".into(),
            "dark".into(),
            "--unknown".into(),
            "--lang=es".into(),
            "positional".into(),
        ]);
        assert_eq!(args.theme.as_deref(), Some("dark"));
        assert_eq!(args.lang.as_deref(), Some("es"));
        assert!(!args.uninstall);
    }

    #[test]
    fn parses_uninstall_flag() {
        let args = Args::parse(vec!["--uninstall".into()]);
        assert!(args.uninstall);
    }

    #[test]
    fn parses_daily_flag() {
        let args = Args::parse(vec!["--daily".into()]);
        assert!(args.daily);
    }
}
