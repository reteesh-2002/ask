pub enum Tool<'a> {
    Weather,
    Find(&'a str),
    App(&'a str),
    Open(&'a str),
    Memory,
    Explain,
    Clarify,
    Raw,
    LastError,
}
pub fn parse<'a>(q: &'a str, previous: Option<&'a str>) -> Option<Tool<'a>> {
    let text = q.trim().strip_prefix('/').unwrap_or(q.trim());
    let lower = text.trim_end_matches('?').to_ascii_lowercase();
    if [
        "weather",
        "wather",
        "find me current weather",
        "find me the weather",
        "what is the weather",
        "what's the weather",
        "what is weather",
        "what is wather",
        "current weather",
        "show me the weather",
    ]
    .iter()
    .any(|prefix| {
        lower.strip_prefix(prefix).is_some_and(|tail| {
            tail.is_empty()
                || tail.starts_with(" in ")
                || tail.starts_with(" for ")
                || matches!(tail, " now" | " today" | " right now")
        })
    }) {
        return Some(Tool::Weather);
    }
    match lower.as_str() {
        "topmem explain" => return Some(Tool::Explain),
        "who is using the most"
        | "what is using the most"
        | "sabse jyada kon use kar raha hai"
        | "sabse zyada kaun use kar raha hai" => return Some(Tool::Clarify),
        "topmem raw" => return Some(Tool::Raw),
        "topmem"
        | "what is consuming my ram"
        | "what's consuming my ram"
        | "what is using my ram"
        | "what's using my ram"
        | "what is using the most memory"
        | "who is using the most ram"
        | "what's using the most ram"
        | "sabse jyada ram kaun use kar raha hai"
        | "top memory processes" => return Some(Tool::Memory),
        "why did my last command fail" | "why did my previous command fail" => {
            return Some(Tool::LastError);
        }
        _ => {}
    }
    if let Some(name) = lower
        .strip_prefix("is ")
        .and_then(|v| v.strip_suffix(" installed"))
        && name.contains(' ')
    {
        let original = text.trim_end_matches('?');
        return Some(Tool::App(&original[3..original.len() - " installed".len()]));
    }
    let (verb, arg) = text.split_once(' ')?;
    let arg = arg.trim();
    match verb.to_ascii_lowercase().as_str() {
        "find" if !arg.starts_with('-') && !arg.contains('/') => Some(Tool::Find(arg)),
        "app" => Some(Tool::App(arg)),
        "open" | "launch" => Some(Tool::Open(if arg.eq_ignore_ascii_case("it") {
            previous.unwrap_or("")
        } else {
            arg
        })),
        _ => None,
    }
}

#[derive(Default)]
pub struct Topic(bool, bool);
impl Topic {
    pub fn route<'a>(&mut self, q: &'a str) -> &'a str {
        let key = crate::intent::normalize(q);
        let prev = std::mem::take(&mut self.0);
        let previous_slow = std::mem::take(&mut self.1);
        if matches!(
            key.as_str(),
            "why is my laptop slow" | "why is my pc slow" | "why is my computer slow"
        ) || previous_slow
            && matches!(
                key.as_str(),
                "check again" | "again" | "refresh" | "what about now"
            )
        {
            self.1 = true;
            return "why is my laptop slow";
        }
        let tool = parse(q, None);
        if prev {
            match key.as_str() {
                "why" | "why so much" | "kyu" | "kyun" => {
                    self.0 = true;
                    return "topmem explain";
                }
                "again" | "refresh" | "and total" | "total" | "what about total"
                | "how much is free" | "aur total" => {
                    self.0 = true;
                    return "ram";
                }
                _ if matches!(tool, Some(Tool::Clarify)) => {
                    self.0 = true;
                    return "topmem";
                }
                _ => {}
            }
        }
        self.0 = matches!(tool, Some(Tool::Memory | Tool::Raw | Tool::Explain))
            || (!matches!(
                key.as_str(),
                "what is ram" | "what is memory" | "what is ram usage"
            ) && crate::intent::ram_question(&key));
        q
    }
}

#[test]
fn topic_is_short_lived() {
    let mut t = Topic::default();
    for q in [
        "ram kitna free hai?",
        "how much ram is now avilable",
        "kitni ram bachi hai",
    ] {
        t.route(q);
        assert_eq!(t.route("who is using the most?"), "topmem");
        assert_eq!(t.route("kyu?"), "topmem explain");
        t.route("hi");
        assert_eq!(t.route("why?"), "why?");
    }
    t.route("what is ram?");
    assert_eq!(t.route("why"), "why");
}
