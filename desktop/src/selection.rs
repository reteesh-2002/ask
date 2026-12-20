use std::{
    io::Read,
    process::{Command, Stdio},
};
pub fn read() -> Result<String, String> {
    let mut child = Command::new("timeout")
        .args([
            "2",
            "wl-paste",
            "--primary",
            "--no-newline",
            "--type",
            "text",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Selection reader unavailable")?;
    let mut buf = Vec::new();
    let result = child
        .stdout
        .take()
        .unwrap()
        .take(crate::document::LIMIT as u64 + 1)
        .read_to_end(&mut buf);
    let status = child.wait().map_err(|_| "Selection reader failed")?;
    if buf.len() > crate::document::LIMIT {
        return Err("Select a shorter excerpt (1 MiB maximum).".into());
    }
    if result.is_err() || !status.success() {
        return Err("No primary text selection. Select text in a supported app and retry.".into());
    }
    validate(buf)
}
fn validate(buf: Vec<u8>) -> Result<String, String> {
    let s = String::from_utf8(buf).map_err(|_| "Select UTF-8 text.")?;
    if s.trim().is_empty() || s.chars().any(|c| c.is_control() && !"\n\t\r".contains(c)) {
        return Err("Select plain text first.".into());
    }
    Ok(s)
}
#[test]
fn rejects_binary() {
    assert!(validate(vec![0]).is_err());
    assert!(validate(vec![255]).is_err());
    assert_eq!(validate(b"--fix\n".to_vec()).unwrap(), "--fix\n")
}

pub fn paths(args: impl Iterator<Item = String>) -> Result<String, String> {
    let mut paths = Vec::new();
    for value in args.take(6) {
        if paths.len() == 5
            || value.chars().any(char::is_control)
            || value.trim() != value
            || !std::path::Path::new(&value).is_absolute()
        {
            return Err("Choose one to five absolute local paths.".into());
        }
        paths.push(value);
    }
    if paths.is_empty() {
        return Err("No files selected.".into());
    }
    Ok(paths.join("\n"))
}
#[test]
fn paths_are_data() {
    assert_eq!(
        paths(["/tmp/a", "/tmp/b"].into_iter().map(String::from)).unwrap(),
        "/tmp/a\n/tmp/b"
    );
    assert!(paths(["--selection"].into_iter().map(String::from)).is_err());
    assert!(paths(std::iter::repeat_n("/x".to_owned(), 6)).is_err());
}

pub fn piped(input: impl Read) -> Result<String, String> {
    let mut bytes = Vec::new();
    input
        .take(crate::document::LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Cannot read editor selection")?;
    if bytes.len() > crate::document::LIMIT {
        return Err("Editor input exceeds 1 MiB.".into());
    }
    validate(bytes)
}
#[test]
fn editor_boundary() {
    assert_eq!(piped("hello\n".as_bytes()).unwrap(), "hello\n");
    assert!(piped(&[0][..]).is_err());
    assert!(piped(std::io::repeat(b'x')).is_err());
}
