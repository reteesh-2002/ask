use std::process::Command;

pub fn query(name: &str) -> Result<String, String> {
    validate_name(name)?;
    if matches!(name.to_ascii_lowercase().as_str(), "it" | "this" | "that") {
        return Ok("Which package? Try /package NAME.".into());
    }
    let normalized = name.to_ascii_lowercase();
    let name = normalized.as_str();
    let output = Command::new("/usr/bin/pacman")
        .env("PATH", "/usr/bin")
        .env("LC_ALL", "C")
        .args(["-Q", "--", name])
        .output()
        .map_err(|e| format!("error: failed to run /usr/bin/pacman: {e}"))?;
    let result = classify_output(name, output.status.code(), &output.stdout, &output.stderr)?;
    if !output.status.success()
        && let Some(app) = crate::apps::info(name)
    {
        return Ok(format!("Application found · {app}"));
    }
    if output.status.success() || !(5..=40).contains(&name.len()) {
        return Ok(result);
    }
    // -Slq lists cached repository names only. Never sync or install.
    if let Ok(list) = Command::new("/usr/bin/pacman")
        .env("PATH", "/usr/bin")
        .args(["-Slq"])
        .output()
        && list.status.success()
        && let Ok(text) = std::str::from_utf8(&list.stdout)
        && let Some(candidate) = suggestion(name, text)
    {
        return Ok(format!(
            "{result} Did you mean {candidate}? Try /package {candidate}."
        ));
    }
    Ok(result)
}

fn suggestion<'a>(name: &str, list: &'a str) -> Option<&'a str> {
    let limit = if name.len() >= 7 { 2 } else { 1 };
    let mut best = limit + 1;
    let mut pick = None;
    for candidate in list.lines().filter(|c| {
        c.len().abs_diff(name.len()) <= limit && c.as_bytes().first() == name.as_bytes().first()
    }) {
        if candidate == name {
            return None;
        }
        let mut row: Vec<usize> = (0..=name.len()).collect();
        for (i, b) in candidate.bytes().enumerate() {
            let mut diag = row[0];
            row[0] = i + 1;
            for (j, a) in name.bytes().enumerate() {
                let above = row[j + 1];
                row[j + 1] = (diag + usize::from(a != b)).min(1 + row[j].min(above));
                diag = above;
            }
        }
        let distance = row[name.len()];
        if distance < best {
            best = distance;
            pick = Some(candidate)
        } else if distance == best && pick != Some(candidate) {
            pick = None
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

fn classify_output(
    name: &str,
    code: Option<i32>,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<String, String> {
    if code == Some(0) {
        return std::str::from_utf8(stdout)
            .map(|s| format!("Installed · {}", s.trim_end()))
            .map_err(|e| format!("error: invalid utf-8 output: {e}"));
    }
    let err = String::from_utf8_lossy(stderr).trim().to_string();
    if code == Some(1) && err == format!("error: package '{name}' was not found") {
        return Ok(format!(
            "{name} is not installed under that exact pacman name."
        ));
    }
    let status = code.map_or_else(|| "signal".to_string(), |c| c.to_string());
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
        assert!(db_err.unwrap_err().starts_with("error: pacman exited (1):"));

        let sig_err = classify_output("rust", None, b"", b"");
        assert!(
            sig_err
                .unwrap_err()
                .starts_with("error: pacman exited (signal):")
        );
    }
}
