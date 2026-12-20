use html5ever::tokenizer::{
    BufferQueue, StartTag, Token, TokenSink, TokenSinkResult, Tokenizer, states::RawKind,
};
use std::{cell::RefCell, collections::HashSet};

#[derive(Default)]
struct Page {
    stack: Vec<(String, bool)>,
    text: String,
    lines: Vec<String>,
    overflow: bool,
}
impl Page {
    fn flush(&mut self) {
        let line = crate::clean(&self.text)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        self.text.clear();
        if !line.is_empty() {
            self.lines.push(line)
        }
    }
    fn hidden(&self) -> bool {
        self.stack.last().is_some_and(|s| s.1)
    }
}
#[derive(Default)]
struct Sink(RefCell<Page>);
impl TokenSink for Sink {
    type Handle = ();
    fn process_token(&self, t: Token, _: u64) -> TokenSinkResult<()> {
        let mut p = self.0.borrow_mut();
        if p.overflow {
            return TokenSinkResult::Continue;
        }
        match t {
            Token::CharacterTokens(s) if !p.hidden() => p.text.push_str(&s),
            Token::TagToken(t) => {
                let name = t.name.as_ref();
                if matches!(
                    name,
                    "p" | "div"
                        | "li"
                        | "section"
                        | "article"
                        | "blockquote"
                        | "pre"
                        | "h1"
                        | "h2"
                        | "h3"
                        | "h4"
                        | "h5"
                        | "h6"
                        | "br"
                ) {
                    p.flush()
                }
                if t.kind != StartTag {
                    if let Some(i) = p.stack.iter().rposition(|s| s.0 == name) {
                        p.stack.truncate(i)
                    }
                } else if !matches!(
                    name,
                    "area"
                        | "base"
                        | "br"
                        | "col"
                        | "embed"
                        | "hr"
                        | "img"
                        | "input"
                        | "link"
                        | "meta"
                        | "param"
                        | "source"
                        | "track"
                        | "wbr"
                ) {
                    if p.stack.len() >= 256 {
                        p.overflow = true;
                        return TokenSinkResult::Continue;
                    }
                    let hidden = p.hidden()
                        || matches!(
                            name,
                            "script" | "style" | "nav" | "head" | "template" | "noscript"
                        )
                        || t.attrs.iter().any(|a| match a.name.local.as_ref() {
                            "hidden" => true,
                            "aria-hidden" => a.value.eq_ignore_ascii_case("true"),
                            "style" => {
                                let css = a
                                    .value
                                    .split_whitespace()
                                    .collect::<String>()
                                    .to_ascii_lowercase();
                                css.contains("display:none") || css.contains("visibility:hidden")
                            }
                            _ => false,
                        });
                    p.stack.push((name.to_owned(), hidden));
                    if name == "script" {
                        return TokenSinkResult::RawData(RawKind::ScriptData);
                    }
                    if name == "style" {
                        return TokenSinkResult::RawData(RawKind::Rawtext);
                    }
                }
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}
fn words(s: &str) -> HashSet<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '_')
        .map(str::to_lowercase)
        .filter(|w| {
            !matches!(
                w.as_str(),
                "" | "a"
                    | "the"
                    | "is"
                    | "of"
                    | "in"
                    | "and"
                    | "where"
                    | "what"
                    | "how"
                    | "when"
                    | "to"
                    | "are"
                    | "does"
                    | "do"
                    | "was"
                    | "for"
                    | "on"
                    | "it"
            )
        })
        .collect()
}
pub fn rank(body: &str, html: bool, question: &str) -> Vec<String> {
    let lines = if html {
        let input = BufferQueue::default();
        input.push_back(body.into());
        let tokenizer = Tokenizer::new(Sink::default(), Default::default());
        let _ = tokenizer.feed(&input);
        tokenizer.end();
        let mut page = tokenizer.sink.0.into_inner();
        page.flush();
        page.lines
    } else {
        body.lines().map(crate::clean).collect()
    };
    let query = words(question);
    let mut hits: Vec<_> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| {
            let score = query.intersection(&words(line)).count();
            (score > 0).then_some((std::cmp::Reverse(score), i))
        })
        .collect();
    hits.sort_unstable();
    hits.truncate(5);
    hits.sort_by_key(|h| h.1);
    hits.into_iter()
        .map(|(_, i)| {
            let mut line: String = lines[i].chars().take(550).collect();
            if line.len() < lines[i].len() {
                line.push('…')
            }
            format!("[P{}] {line}", i + 1)
        })
        .collect()
}
#[test]
fn ignores_hidden_and_ranks() {
    let html = "<nav>alpha</nav><style>alpha</style><script>alpha</script><div hidden><p>alpha</p></div><p style='display:none'>alpha</p><p aria-hidden='true'>alpha</p><p>Alpha\0 beta\x07</p><p>Delta alpha</p>";
    assert_eq!(
        rank(html, true, "alpha"),
        ["[P1] Alpha beta", "[P2] Delta alpha"]
    );
    assert_eq!(
        rank(
            "w1\nw2\nw1\nw1 w2\nother\nw1 w2 w3\nw1\nw1 w2 w3",
            false,
            "w1 w2 w3"
        ),
        [
            "[P1] w1",
            "[P2] w2",
            "[P4] w1 w2",
            "[P6] w1 w2 w3",
            "[P8] w1 w2 w3"
        ]
    );
}
