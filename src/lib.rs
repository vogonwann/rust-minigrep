use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub struct Config {
    pub query: String,
    pub filename: Option<String>,
    pub ignore_case: bool,
    pub count_only: bool,
    pub invert_match: bool,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let mut filename = None;
        let mut count_only = false;
        let mut invert_match = false;

        for arg in &args[2..] {
            if arg == "--count" {
                count_only = true;
            } else if arg == "--invert-match" {
                invert_match = true;
            } else if filename.is_none() {
                filename = Some(arg.clone());
            } else {
                return Err("too many arguments");
            }
        }

        let ignore_case = std::env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            filename,
            ignore_case,
            count_only,
            invert_match,
        })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    match config.filename {
        Some(filename) => {
            let file = File::open(&filename)?;
            let reader = BufReader::new(file);

            if config.count_only {
                let count = count_matches(
                    reader,
                    &config.query,
                    config.ignore_case,
                    config.invert_match,
                )?;
                println!("{}", count);
            } else {
                run_reader(
                    reader,
                    &config.query,
                    config.ignore_case,
                    config.invert_match,
                )?;
            }
        }
        None => {
            let stdin = std::io::stdin();
            let reader = stdin.lock();

            if config.count_only {
                let count = count_matches(
                    reader,
                    &config.query,
                    config.ignore_case,
                    config.invert_match,
                )?;
                println!("{}", count);
            } else {
                run_reader(
                    reader,
                    &config.query,
                    config.ignore_case,
                    config.invert_match,
                )?;
            }
        }
    }

    Ok(())
}

pub fn run_reader<R: BufRead>(
    reader: R,
    query: &str,
    ignore_case: bool,
    invert_match: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let normalized_query = normalize_query(query, ignore_case);

    for (i, line) in reader.lines().enumerate() {
        let line = line?;

        let is_match = line_matches(&line, query, normalized_query.as_deref());
        let should_include = if invert_match { !is_match } else { is_match };

        if should_include {
            println!("{}: {}", i + 1, line);
        }
    }

    Ok(())
}

pub fn count_matches<R: BufRead>(
    reader: R,
    query: &str,
    ignore_case: bool,
    invert_match: bool,
) -> Result<usize, Box<dyn std::error::Error>> {
    let normalized_query = normalize_query(query, ignore_case);

    let mut count = 0;

    for line in reader.lines() {
        let line = line?;

        let is_match = line_matches(&line, query, normalized_query.as_deref());
        let should_include = if invert_match { !is_match } else { is_match };

        if should_include {
            count += 1;
        }
    }

    Ok(count)
}

fn line_matches(line: &str, query: &str, normalized_query: Option<&str>) -> bool {
    if let Some(q) = normalized_query {
        line.to_lowercase().contains(q)
    } else {
        line.contains(query)
    }
}

fn normalize_query(query: &str, ignore_case: bool) -> Option<String> {
    if ignore_case {
        Some(query.to_lowercase())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn normalize_query_returns_lowercase_when_ignore_case_is_true() {
        let result = normalize_query("RuSt", true);
        assert_eq!(Some("rust".to_string()), result);
    }

    #[test]
    fn normalize_query_returns_none_when_ignore_case_is_false() {
        let result = normalize_query("RuSt", false);
        assert_eq!(None, result);
    }

    #[test]
    fn line_matches_returns_true_for_exact_match() {
        let normalized: Option<String> = None;
        let result = line_matches("rust is great", "rust", normalized.as_deref());
        assert!(result);
    }

    #[test]
    fn line_matches_returns_false_when_case_does_not_match() {
        let normalized: Option<String> = None;
        let result = line_matches("Rust is great", "rust", normalized.as_deref());
        assert!(!result);
    }

    #[test]
    fn line_matches_returns_true_when_ignore_case_is_enabled() {
        let normalized = Some("rust".to_string());
        let result = line_matches("Rust is great", "rust", normalized.as_deref());
        assert!(result);
    }

    #[test]
    fn build_creates_config_with_filename() {
        let args = vec![
            "minigrep".to_string(),
            "rust".to_string(),
            "file.txt".to_string(),
        ];

        let config = Config::build(&args).unwrap();

        assert_eq!("rust", config.query);
        assert_eq!(Some("file.txt".to_string()), config.filename);
        assert!(!config.count_only);
        assert!(!config.invert_match);
    }

    #[test]
    fn build_creates_config_with_count_flag() {
        let args = vec![
            "minigrep".to_string(),
            "rust".to_string(),
            "--count".to_string(),
        ];

        let config = Config::build(&args).unwrap();

        assert_eq!("rust", config.query);
        assert_eq!(None, config.filename);
        assert!(config.count_only);
        assert!(!config.invert_match);
    }

    #[test]
    fn build_returns_error_when_not_enough_arguments() {
        let args = vec!["minigrep".to_string()];

        let result = Config::build(&args);

        assert!(result.is_err());
    }

    #[test]
    fn count_matches_counts_case_sensitive_matches() {
        let input = "\
Rust
rust
hello
rustacean
";

        let reader = Cursor::new(input);
        let count = count_matches(reader, "rust", false, false).unwrap();

        assert_eq!(2, count);
    }

    #[test]
    fn count_matches_counts_non_matching_lines_when_invert_match_is_enabled() {
        let input = "\
Rust
rust
hello
world
";

        let reader = Cursor::new(input);
        let count = count_matches(reader, "rust", false, true).unwrap();

        assert_eq!(3, count);
    }

    #[test]
    fn count_matches_counts_non_matching_lines_case_insensitively_when_inverted() {
        let input = "\
Rust
rust
hello
world
";

        let reader = Cursor::new(input);
        let count = count_matches(reader, "rust", true, true).unwrap();

        assert_eq!(2, count);
    }

    #[test]
    fn build_config_with_invert_match_flag() {
        let args = vec![
            "minigrep".to_string(),
            "rust".to_string(),
            "--invert-match".to_string(),
        ];

        let config = Config::build(&args).unwrap();

        assert_eq!("rust", config.query);
        assert_eq!(None, config.filename);
        assert!(!config.count_only);
        assert!(config.invert_match);
    }

    #[test]
    fn build_config_with_count_and_invert_match_flags() {
        let args = vec![
            "minigrep".to_string(),
            "rust".to_string(),
            "--count".to_string(),
            "--invert-match".to_string(),
        ];

        let config = Config::build(&args).unwrap();

        assert_eq!("rust", config.query);
        assert_eq!(None, config.filename);
        assert!(config.count_only);
        assert!(config.invert_match);
    }

    #[test]
    fn build_returns_error_when_too_many_arguments_provided() {
        let args = vec![
            "minigrep".to_string(),
            "rust".to_string(),
            "file1.txt".to_string(),
            "file2.txt".to_string(),
        ];

        let result = Config::build(&args);

        assert!(result.is_err());
    }

    #[test]
    fn count_matches_counts_case_insensitive_matches() {
        let input = "\
Rust
rust
hello
rustacean
";

        let reader = Cursor::new(input);
        let count = count_matches(reader, "rust", true, false).unwrap();

        assert_eq!(3, count);
    }
}
