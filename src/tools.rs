pub enum Tool<'a> {
    Weather,
    Find(&'a str),
    App(&'a str),
    Open(&'a str),
    Memory,
    Explain,
    Clarify,
    FileQuestion,
    Raw,
    LastError,
}
// Normalize only discovery instructions. Preserve arbitrary filenames for ordinary find.
fn resume_query(q: &str) -> Option<&'static str> {
    if q.contains(['/', '\\']) || q.chars().any(char::is_control) {
        return None;
    }
    let lower = q
        .trim_end_matches(['?', '!', '.'])
        .to_lowercase()
        .replace('é', "e")
        .replace(',', " ");
    let words: Vec<_> = lower.split_whitespace().collect();
    // Parse the action, target and location independently. Unknown modifiers
    // may narrow the request, so do not silently discard them.
    let words = words.as_slice();
    let mut scope = None;
    let mut request = words.windows(2).any(|pair| {
        matches!(
            pair,
            ["look", "for" | "inside" | "in" | "through" | "up"]
                | ["are" | "is", "there"]
                | ["track", "down"]
                | ["point", "me"]
                | ["do", "i"]
                | ["pull" | "bring" | "dig", "up"]
                | ["check", "if"]
        )
    });
    let mut subject = false;
    let mut personal = false;
    let mut check = false;
    for &w in words {
        match w {
            "resume" | "resumes" | "resuem" | "cv" | "cvs" => subject = true,
            "find" | "show" | "list" | "locate" | "search" | "where" | "where's" | "dhundo"
            | "dhundho" | "dhoondo" | "khojo" | "kahan" | "kaha" | "dikhao" | "see" | "grab" => {
                request = true
            }
            "check" => check = true,
            "documents" | "downloads" | "desktop" if scope.is_none() => scope = Some(w),
            "my" | "mera" | "meri" | "mere" => personal = true,
            // Politeness and framing
            "i" | "i'm" | "would" | "could" | "can" | "you" | "please" | "need" | "want"
            | "trying" | "help" | "tell" | "me" | "give" | "to" | "look" | "track" | "down"
            | "point" | "do" | "have" | "if" | "pull" | "bring" | "dig" | "up" | "files"
            | "file" | "directory" | "inside" | "under" | "within" | "saved" | "stored"
            | "folder" | "in" | "from" | "through" | "there" | "sitting" | "the" | "a" | "any"
            | "all" | "every" | "single" | "of" | "copies" | "and" | "or" | "is" | "are"
            | "for" | "mein" | "meine" | "hai" | "hain" => (),
            _ => return None,
        }
    }
    request |= check && scope.is_some() && words.contains(&"for");
    if !subject || !request {
        return None;
    }
    match scope {
        Some("documents") => Some("resume in Documents"),
        Some("downloads") => Some("resume in Downloads"),
        Some("desktop") => Some("resume in Desktop"),
        None if personal || !matches!(words, ["find", _]) => Some("my resume"),
        // A bare find command still searches the working directory.
        None if matches!(words, ["find", "resumes" | "cvs"]) => Some("resume"),
        _ => None,
    }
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
    if let Some(term) = resume_query(text) {
        return Some(Tool::Find(term));
    }
    // Ambiguous references and unsupported actions must not trigger a scan.
    if lower.split_whitespace().any(|w| {
        matches!(
            w.trim_end_matches(['.', '!']),
            "resume" | "résumé" | "cv" | "resumes" | "cvs"
        )
    }) && ([
        "what about ",
        "what should i do with ",
        "delete ",
        "remove ",
        "move ",
        "rename ",
        "find my ",
        "find all ",
        "dig up ",
        "bring up ",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
        || matches!(lower.as_str(), "my resume" | "my cv" | "my résumé"))
    {
        return Some(Tool::FileQuestion);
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

#[test]
fn resume_requests_stay_within_the_named_scope() {
    for (q, scope) in [
        ("Please locate my CVs in Downloads!", "resume in Downloads"),
        ("Find my résumés in Desktop", "resume in Desktop"),
        ("Find Notes.md in Documents", "Notes.md in Documents"),
        ("find resume.pdf", "resume.pdf"),
        ("find resume", "resume"),
    ] {
        assert!(
            matches!(parse(q,None),Some(Tool::Find(value)) if value==scope),
            "{q}"
        );
    }
    for q in [
        "delete my resume",
        "resume music",
        "open my CV",
        "where is my CV in /tmp",
        "where are my resumes in Downloads and Desktop",
        "rewrite my CV",
        "please move that resume",
        "create my resume",
        "search the web for resume templates",
        "show my resume in ../private",
    ] {
        assert!(!matches!(parse(q, None), Some(Tool::Find(_))), "{q}");
    }
}

#[test]
fn discovery_phrases_and_ambiguous_actions() {
    for q in [
        "Look for my resume in my Documents folder.",
        "Help me locate CVs under Documents!",
        "Do I have a resume in Documents?",
        "Look up my resume in the Documents folder",
        "Are there resumes in my Documents?",
        "Show me every CV saved in Documents",
        "List all resumes and CVs inside Documents",
        "Look through Documents and find all of my resumes",
    ] {
        assert!(matches!(
            parse(q, None),
            Some(Tool::Find("resume in Documents"))
        ));
    }
    for q in [
        "Move my resume to Desktop",
        "What about my resume?",
        "Find my resume in Documents and Downloads",
    ] {
        assert!(matches!(parse(q, None), Some(Tool::FileQuestion)));
    }
}
