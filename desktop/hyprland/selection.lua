-- Optional Hyprland Lua binding. Check the chord before sourcing.
hl.bind("SUPER + A", hl.dsp.exec_cmd(os.getenv("HOME") .. "/Projects/ask/desktop/target/release/ask-desktop --selection"))
