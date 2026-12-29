use std::io::ErrorKind;
use std::process::{Command, Output};

enum LocalStatus {
    Installed(String),
    Absent(String),
}

pub fn query(name: &str) -> Result<String, String> {
    validate_name(name)?;
    let normalized = name.to_ascii_lowercase();
    let name = normalized.as_str();
    if matches!(name, "it" | "this" | "that" | "them" | "these" | "those") {
        return Ok("Which package? Try /package NAME.".into());
    }
    let local = query_local(name);
    if let Err(reason) = &local
        && let Some(app) = crate::apps::info(name)
    {
        return Ok(format!("{app} · {reason}"));
    }
    let result = match local? {
        LocalStatus::Installed(info) => {
            let pkg = info
                .strip_prefix("Installed · ")
                .and_then(|s| s.split_whitespace().next())
                .unwrap_or("");
            if !pkg.is_empty() && pkg != name {
                return Ok(format!("{info} (provides {name})"));
            }
            return Ok(info);
        }
        LocalStatus::Absent(msg) => msg,
    };
    let alternates = alternate_names(name);
    for alias in &alternates {
        if let LocalStatus::Installed(info) = query_local(alias)? {
            let pkg = info.strip_prefix("Installed · ").unwrap_or(&info);
            return Ok(format!(
                "{result} Alternate package installed · {pkg}. Try /package {alias}."
            ));
        }
    }
    if let Some(app) = crate::apps::info(name) {
        return Ok(format!("Application found · {app}"));
    }
    // -Slq lists cached repository names only. Never sync or install.
    match query_cached_repos() {
        Ok(text) => {
            let mut best_alias: Option<usize> = None;
            for line in text.lines() {
                if line == name {
                    return Ok(format!(
                        "{result} Available in cached repositories as {name}."
                    ));
                }
                if let Some(pos) = alternates.iter().position(|a| a == line)
                    && best_alias.is_none_or(|best| pos < best)
                {
                    best_alias = Some(pos);
                }
            }
            if let Some(pos) = best_alias {
                let alias = &alternates[pos];
                return Ok(format!(
                    "{result} Alternate package available in cached repositories: {alias}. Try /package {alias}."
                ));
            }
            if (5..=40).contains(&name.len())
                && let Some(candidate) = suggestion(name, &text)
            {
                return Ok(format!(
                    "{result} Did you mean {candidate}? Try /package {candidate}."
                ));
            }
            Ok(format!("{result} Not found in cached repositories either."))
        }
        Err(reason) => Ok(format!("{result} {reason}")),
    }
}

fn run_pacman(args: &[&str]) -> Result<Output, String> {
    Command::new("/usr/bin/pacman")
        .env("PATH", "/usr/bin")
        .env("LC_ALL", "C")
        .args(args)
        .output()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => "error: /usr/bin/pacman is unavailable (not found)".into(),
            ErrorKind::PermissionDenied => {
                "error: /usr/bin/pacman is unavailable (permission denied)".into()
            }
            _ => format!("error: failed to run /usr/bin/pacman: {e}"),
        })
}

fn query_local(name: &str) -> Result<LocalStatus, String> {
    let output = run_pacman(&["-Q", "--", name])?;
    let result = classify_output(name, output.status.code(), &output.stdout, &output.stderr)?;
    Ok(if output.status.success() {
        LocalStatus::Installed(result)
    } else {
        LocalStatus::Absent(result)
    })
}

fn query_cached_repos() -> Result<String, &'static str> {
    let list = run_pacman(&["-Slq"]).map_err(|_| "Cached repository list is unavailable.")?;
    if !list.status.success() {
        return Err("Cached repository list is unavailable.");
    }
    let text =
        String::from_utf8(list.stdout).map_err(|_| "Cached repository list is unavailable.")?;
    if text.trim().is_empty() {
        return Err("Cached repository list is empty or unavailable.");
    }
    Ok(text)
}

fn alternate_names(name: &str) -> Vec<String> {
    let static_aliases: &[&str] = match name {
        "anydesk" => &["anydesk-bin"],
        "mindustry" => &["mindustry-bin", "mindustry-git"],
        "python3" | "python-3" => &["python"],
        "pip" | "pip3" => &["python-pip"],
        "node" | "node.js" => &["nodejs"],
        "golang" => &["go"],
        "rustc" | "cargo" | "rustlang" => &["rust", "rustup"],
        "g++" | "gcc-c++" | "gcc-g++" => &["gcc"],
        "clang++" => &["clang"],
        "nvim" => &["neovim"],
        "vscode" | "vs-code" => &["code", "visual-studio-code-bin"],
        "rg" => &["ripgrep"],
        "fdfind" | "fd-find" => &["fd"],
        "batcat" => &["bat"],
        "sqlite3" => &["sqlite"],
        "psql" => &["postgresql"],
        "mysql" => &["mariadb"],
        "ssh" | "sshd" | "scp" => &["openssh"],
        "dig" | "nslookup" => &["bind"],
        "ping" => &["iputils"],
        "ifconfig" => &["net-tools"],
        "crontab" => &["cronie"],
        "awk" => &["gawk"],
        "gh" => &["github-cli"],
        "libreoffice" => &["libreoffice-fresh", "libreoffice-still"],
        "7z" | "7za" => &["7zip", "p7zip"],
        "docker-ce" => &["docker"],

        "java" => &["jre-openjdk", "jdk-openjdk"],
        "javac" | "jdk" => &["jdk-openjdk"],
        "chrome" => &["google-chrome"],

        "build-essential" => &["base-devel"],
        _ => &[],
    };
    let mut out = Vec::new();
    let mut push_unique = |cand: String| {
        if cand != name && validate_name(&cand).is_ok() && !out.contains(&cand) {
            out.push(cand);
        }
    };
    for &alias in static_aliases {
        push_unique(alias.to_string());
    }
    if name.contains('_') {
        push_unique(name.replace('_', "-"));
    }
    if name.contains('-') {
        push_unique(name.replace('-', "_"));
    }
    out
}

fn matches_prefix(a: &[u8], b: &[u8]) -> bool {
    !a.is_empty()
        && !b.is_empty()
        && (a[0] == b[0] || (a.len() >= 2 && b.len() >= 2 && a[0] == b[1] && a[1] == b[0]))
}

fn edit_distance(
    a: &[u8],
    b: &[u8],
    prev2: &mut Vec<usize>,
    prev: &mut Vec<usize>,
    curr: &mut Vec<usize>,
) -> usize {
    let m = a.len();
    prev2.clear();
    prev2.resize(m + 1, 0);
    prev.clear();
    prev.extend(0..=m);
    curr.clear();
    curr.resize(m + 1, 0);
    for i in 1..=b.len() {
        curr[0] = i;
        for j in 1..=m {
            let cost = usize::from(b[i - 1] != a[j - 1]);
            let mut val = (prev[j - 1] + cost).min(1 + curr[j - 1].min(prev[j]));
            if i > 1 && j > 1 && b[i - 1] == a[j - 2] && b[i - 2] == a[j - 1] {
                val = val.min(prev2[j - 2] + 1);
            }
            curr[j] = val;
        }
        std::mem::swap(prev2, prev);
        std::mem::swap(prev, curr);
    }
    prev[m]
}

fn suggestion<'a>(name: &str, list: &'a str) -> Option<&'a str> {
    let limit = if name.len() >= 7 { 2 } else { 1 };
    let target = name.as_bytes();
    let mut best = limit + 1;
    let mut pick = None;
    let (mut prev2, mut prev, mut curr) = (Vec::new(), Vec::new(), Vec::new());
    for candidate in list
        .lines()
        .filter(|c| c.len().abs_diff(name.len()) <= limit && matches_prefix(target, c.as_bytes()))
    {
        if candidate == name {
            return None;
        }
        let distance = edit_distance(
            target,
            candidate.as_bytes(),
            &mut prev2,
            &mut prev,
            &mut curr,
        );
        if distance < best {
            best = distance;
            pick = Some(candidate);
        } else if distance == best && pick != Some(candidate) {
            pick = None;
        }
    }
    pick
}

pub fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > 255 || name.starts_with(['-', '.']) {
        return Err("error: invalid package name".to_string());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'@' | b'.' | b'_' | b'+' | b'-'))
    {
        return Err("error: invalid package name".to_string());
    }
    Ok(())
}

fn is_unavailable_stderr(err: &str) -> bool {
    let lower = err.to_ascii_lowercase();
    [
        "failed to initialize alpm",
        "could not open",
        "could not register",
        "failed to read",
        "unable to lock",
        "database file",
        "permission denied",
        "no such file or directory",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn classify_output(
    name: &str,
    code: Option<i32>,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<String, String> {
    if code == Some(0) {
        let text = std::str::from_utf8(stdout)
            .map_err(|e| format!("error: invalid utf-8 output: {e}"))?
            .trim_end();
        if text.is_empty() {
            return Err("error: pacman exited (0): empty output".to_string());
        }
        return Ok(format!("Installed · {text}"));
    }
    let err = String::from_utf8_lossy(stderr).trim().to_string();
    if code == Some(1) && err == format!("error: package '{name}' was not found") {
        return Ok(format!(
            "{name} is not installed under that exact pacman name."
        ));
    }
    let status = code.map_or_else(|| "signal".to_string(), |c| c.to_string());
    if is_unavailable_stderr(&err) {
        return Err(format!(
            "error: pacman exited ({status}): {err} (pacman unavailable)"
        ));
    }
    Err(format!("error: pacman exited ({status}): {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_is_only_a_hint() {
        assert_eq!(
            suggestion("firefixx", "firefox\nfirefox\nfreetype"),
            Some("firefox")
        );
        assert_eq!(suggestion("firefox", "firefox\nfirebox"), None);
        assert_eq!(suggestion("firedox", "firefox\nfirebox"), None);
    }

    #[test]
    fn detects_transposition_and_first_pair_swap() {
        assert_eq!(suggestion("pytohn", "python\npytest"), Some("python"));
        assert_eq!(suggestion("ifrefox", "firefox\nfirebox"), Some("firefox"));
        assert_eq!(suggestion("firex", "firefox"), None);
    }

    #[test]
    fn alternates_resolve_aliases_and_separators() {
        assert_eq!(
            alternate_names("vscode"),
            vec!["code", "visual-studio-code-bin"]
        );
        assert_eq!(alternate_names("python3"), vec!["python"]);
        assert_eq!(alternate_names("foo_bar"), vec!["foo-bar"]);
        assert_eq!(alternate_names("foo-bar"), vec!["foo_bar"]);
        assert!(alternate_names("_leading").is_empty());
        assert!(alternate_names("rust").is_empty());
    }

    #[test]
    fn validates_package_names() {
        assert!(validate_name("rust").is_ok());
        assert!(validate_name("lib32-gcc_14+git@1.0").is_ok());
        assert!(validate_name("").is_err());
        assert!(validate_name("-bad").is_err());
        assert!(validate_name(".hidden").is_err());
        assert!(validate_name("bad name").is_err());
        assert!(validate_name("bad;rm").is_err());
        assert!(validate_name("a/b").is_err());
    }

    #[test]
    fn classifies_installed_absent_and_errors() {
        let ok = classify_output("rust", Some(0), b"rust 1:1.80.0-1\n", b"");
        assert_eq!(ok.as_deref(), Ok("Installed · rust 1:1.80.0-1"));

        let absent = classify_output(
            "no-such-pkg",
            Some(1),
            b"",
            b"error: package 'no-such-pkg' was not found\n",
        );
        assert_eq!(
            absent.unwrap(),
            "no-such-pkg is not installed under that exact pacman name."
        );

        let db_err = classify_output("rust", Some(1), b"", b"error: failed to initialize alpm\n");
        let db_msg = db_err.unwrap_err();
        assert!(db_msg.starts_with("error: pacman exited (1):"));
        assert!(db_msg.contains("unavailable"));

        let open_err = classify_output("rust", Some(1), b"", b"error: could not open file\n");
        assert!(open_err.unwrap_err().contains("unavailable"));

        let empty_ok = classify_output("rust", Some(0), b" \n", b"");
        assert!(
            empty_ok
                .unwrap_err()
                .starts_with("error: pacman exited (0):")
        );

        let sig_err = classify_output("rust", None, b"", b"");
        assert!(
            sig_err
                .unwrap_err()
                .starts_with("error: pacman exited (signal):")
        );
    }
}
