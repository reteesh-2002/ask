// src/desktop.rs
pub fn name(text: &str) -> Option<&str> {
    let (mut in_entry, mut app_name, mut is_app, mut has_exec, mut dbus) =
        (false, None, false, false, false);

    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if in_entry {
                break;
            }
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "Name" if app_name.is_none() => {
                if v.is_empty() || v.chars().any(char::is_control) {
                    return None;
                }
                app_name = Some(v);
            }
            "Type" => is_app = v == "Application",
            "Exec" => has_exec = !v.is_empty() && !v.chars().any(char::is_control),
            "DBusActivatable" => dbus = v == "true",
            "Hidden" | "NoDisplay" | "Terminal" if v == "true" => return None,
            _ => {}
        }
    }

    (is_app && (has_exec || dbus)).then_some(app_name?)
}

#[cfg(test)]
mod tests {
    use super::name;

    #[test]
    fn accepts_valid_and_dbus() {
        let s = "[Desktop Entry]\nName[fr]=Editeur\nName=Editor\nType=Application\nExec=ed\n[Desktop Action New]\nName=New\n";
        assert_eq!(name(s), Some("Editor"));
        let d = "[Desktop Entry]\nName=BusApp\nType=Application\nDBusActivatable=true\n";
        assert_eq!(name(d), Some("BusApp"));
    }

    #[test]
    fn rejects_invalid_flags_sections_and_controls() {
        for bad in [
            "[Desktop Entry]\nName=A\nType=Link\nExec=a",
            "[Desktop Entry]\nName=A\nType=Application",
            "[Desktop Entry]\nName=A\nType=Application\nExec=a\nHidden=true",
            "[Desktop Entry]\nName=A\nType=Application\nExec=a\nNoDisplay=true",
            "[Desktop Entry]\nName=A\nType=Application\nExec=a\nTerminal=true",
            "[Desktop Entry]\nName=A\x1b[31m\nType=Application\nExec=a",
            "[Desktop Entry]\nName[en]=A\nType=Application\nExec=a",
            "[Desktop Entry]\nType=Application\n[Desktop Entry]\nName=A\nExec=a",
        ] {
            assert_eq!(name(bad), None);
        }
    }
}
