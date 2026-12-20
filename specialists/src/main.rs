use harper_core::{
    Dialect, Document,
    linting::{LintGroup, Linter},
    spell::FstDictionary,
};
use ort::{session::Session, value::Tensor};
use sentencepiece_rs::SentencePieceProcessor;
use std::{
    collections::HashMap,
    env, fs,
    io::{self, Read},
    path::PathBuf,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn grammar(text: &str) -> String {
    let mut group = LintGroup::new_curated(FstDictionary::curated(), Dialect::American);
    let mut issues = Vec::new();
    let mut fence = false;
    let mut skipped = 0;
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            fence = !fence;
            skipped += 1;
            continue;
        }
        if fence
            || line.len() > 8192
            || line.contains("://")
            || line.contains('`')
            || line.contains('/')
        {
            skipped += 1;
            continue;
        }
        let doc = Document::new_plain_english_curated(line);
        let chars: Vec<_> = line.chars().collect();
        let mut lints = group.lint(&doc);
        harper_core::remove_overlaps(&mut lints);
        lints.sort_by_key(|lint| lint.span.start);
        for lint in lints {
            let hint = lint
                .suggestions
                .first()
                .map(|v| v.to_string())
                .unwrap_or_else(|| lint.message.clone());
            issues.push(format!(
                "Line {} · “{}” · {}",
                n + 1,
                lint.get_str(&chars),
                hint
            ));
            if issues.len() == 100 {
                issues.push("Showing the first 100 suggestions.".into());
                return issues.join("\n");
            }
        }
    }
    if skipped > 0 {
        issues.push(format!("Skipped {skipped} technical or oversized lines."))
    }
    if issues.is_empty() {
        "No suggestions for the checked English text.".into()
    } else {
        issues.join("\n")
    }
}
struct Translator {
    source: SentencePieceProcessor,
    vocab: HashMap<String, i64>,
    reverse: Vec<String>,
    start: i64,
    enc: Session,
    dec: Session,
}
impl Translator {
    fn new(dir: &str) -> Result<Self> {
        let root = PathBuf::from(env::var_os("HOME").ok_or("HOME missing")?)
            .join(".local/share/ask/specialists");
        let env = ort::init_from(root.join("libonnxruntime.so.1.32.0"))?.build()?;
        let path = root.join(dir);
        let source = SentencePieceProcessor::open(path.join("source.spm"))?;
        let vocab: HashMap<String, i64> =
            serde_json::from_slice(&fs::read(path.join("vocab.json"))?)?;
        let mut reverse = vec![String::new(); vocab.len()];
        for (piece, &id) in &vocab {
            *reverse.get_mut(id as usize).ok_or("invalid vocabulary")? = piece.clone()
        }
        let config: serde_json::Value =
            serde_json::from_slice(&fs::read(path.join("config.json"))?)?;
        let start = config["decoder_start_token_id"]
            .as_i64()
            .ok_or("no decoder start")?;
        let session = |name: &str| -> Result<Session> {
            Ok(Session::builder(&env)?
                .with_intra_threads(1)?
                .with_inter_threads(1)?
                .commit_from_file(path.join(name))?)
        };
        Ok(Self {
            source,
            vocab,
            reverse,
            start,
            enc: session("encoder_model_quantized.onnx")?,
            dec: session("decoder_model_quantized.onnx")?,
        })
    }
    fn translate(&mut self, line: &str) -> Result<String> {
        let pieces = self.source.encode(line)?;
        let mut ids: Vec<_> = pieces
            .iter()
            .map(|s| *self.vocab.get(s).unwrap_or(&1))
            .collect();
        ids.push(0);
        let n = ids.len();
        let mask = Tensor::from_array(([1, n], vec![1i64; n]))?;
        let encoded = self.enc.run(
            ort::inputs!["input_ids"=>Tensor::from_array(([1,n],ids))?,"attention_mask"=>&mask],
        )?;
        let mut generated = vec![self.start];
        let mut text = String::new();
        for _ in 0..(n * 3 + 16).min(160) {
            let out=self.dec.run(ort::inputs!["input_ids"=>Tensor::from_array(([1,generated.len()],generated.clone()))?,"encoder_attention_mask"=>&mask,"encoder_hidden_states"=>&encoded[0]])?;
            let (shape, scores) = out["logits"].try_extract_tensor::<f32>()?;
            let size = *shape.last().ok_or("missing vocabulary")? as usize;
            let id = scores[scores.len() - size..]
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != self.start as usize)
                .max_by(|a, b| a.1.total_cmp(b.1))
                .ok_or("empty logits")?
                .0;
            if id == 0 {
                if text.trim().is_empty() {
                    return Err("empty translation".into());
                }
                return Ok(text.replace('▁', " ").trim().to_owned());
            }
            text.push_str(self.reverse.get(id).ok_or("unknown output id")?);
            generated.push(id as i64);
        }
        Err("Incomplete translation withheld".into())
    }
}
fn sentences(line: &str) -> Vec<&str> {
    let mut start = 0;
    let mut parts = vec![];
    for (idx, c) in line.char_indices() {
        let end = idx + c.len_utf8();
        if matches!(c, '.' | '?' | '!' | '।')
            && line[end..].starts_with(char::is_whitespace)
            && !line[end..].trim().is_empty()
        {
            parts.push(&line[start..end]);
            start = end
        }
    }
    parts.push(&line[start..]);
    parts
}
fn review(source: &str, translation: &str) -> String {
    static NUMBER: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"[0-9]+(?:[.:,][0-9]+)*").unwrap());
    let mut translated = NUMBER
        .find_iter(translation)
        .map(|m| m.as_str())
        .collect::<Vec<_>>();
    for n in NUMBER.find_iter(source) {
        if let Some(pos) = translated.iter().position(|v| *v == n.as_str()) {
            translated.remove(pos);
        } else {
            return format!("[Number changed · original retained] {source}");
        }
    }
    if source.to_ascii_lowercase().starts_with("do not ")
        && !translation.contains("मत")
        && !translation.contains("न करें")
    {
        return format!("[Check negative instruction · original retained] {source}");
    }
    translation.to_owned()
}
fn normalize_time(s: &str) -> String {
    static CLOCK: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?i)\b(1[01]|0?[1-9])(:[0-5][0-9])?\s*(am|pm)\b").unwrap()
    });
    CLOCK
        .replace_all(s, |caps: &regex::Captures| {
            let hour = caps[1].parse::<usize>().unwrap();
            let period = if caps[3].eq_ignore_ascii_case("am") {
                "morning"
            } else if hour < 6 {
                "afternoon"
            } else {
                "evening"
            };
            format!(
                "{}{} in the {period}",
                &caps[1],
                caps.get(2).map_or("", |m| m.as_str())
            )
        })
        .into_owned()
}
fn split(mut s: &str) -> Vec<&str> {
    let mut parts = vec![];
    while s.len() > 320 {
        let head = &s[..s.floor_char_boundary(320)];
        let pos = head
            .rfind(['.', '।', '?', '!'])
            .filter(|&i| i > 100)
            .map(|i| i + head[i..].chars().next().unwrap().len_utf8())
            .or_else(|| head.rfind(char::is_whitespace).filter(|i| *i > 0))
            .unwrap_or(head.len());
        parts.push(&s[..pos]);
        s = &s[pos..];
    }
    parts.push(s);
    parts
}
fn main() -> Result<()> {
    let mode = env::args()
        .nth(1)
        .ok_or("expected grammar, en-hi or hi-en")?;
    let mut text = String::new();
    io::stdin().take(1048577).read_to_string(&mut text)?;
    if text.len() > 1048576 || text.trim().is_empty() {
        return Err("Provide text up to 1 MiB".into());
    }
    match mode.as_str() {
        "grammar" => println!("{}", grammar(&text)),
        "en-hi" | "hi-en" => {
            let mut tr = Translator::new(&mode)?;
            let parts = text
                .split_inclusive('\n')
                .flat_map(sentences)
                .flat_map(split)
                .collect::<Vec<_>>();
            let mut result = String::new();
            for (i, part) in parts.iter().enumerate() {
                eprintln!("Selection progress {i}/{}", parts.len());
                if part.trim().is_empty() {
                    result.push_str(part);
                    continue;
                }
                result.push_str(&part[..part.len() - part.trim_start().len()]);
                let source = if mode == "en-hi" {
                    normalize_time(part.trim())
                } else {
                    part.trim().to_owned()
                };
                result.push_str(&review(part.trim(), &tr.translate(&source)?));
                result.push_str(&part[part.trim_end().len()..]);
            }
            println!("{result}");
        }
        _ => return Err("unsupported mode".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn number_guard() {
        assert!(review("2.5 dollars", "2 डॉलर").contains("original retained"));
        assert_eq!(review("Cost 2.5 dollars.", "2.5 डॉलर"), "2.5 डॉलर");
        assert!(review("Do not delete files.", "फ़ाइलें हटा दीं।").contains("original retained"));
    }
    #[test]
    fn time() {
        assert_eq!(
            normalize_time("At 10 AM and 6:30 PM."),
            "At 10 in the morning and 6:30 in the evening."
        );
        assert_eq!(normalize_time("I am 12. 12 PM"), "I am 12. 12 PM")
    }
    #[test]
    fn boundaries() {
        let s = "First. Second 1.23! तीसरा। Fine.".repeat(60);
        let parts = sentences(&s)
            .into_iter()
            .flat_map(split)
            .collect::<Vec<_>>();
        assert_eq!(parts.concat(), s);
        assert!(parts.iter().all(|p| p.len() <= 320));
    }
    #[test]
    fn grammar_protected() {
        let r = grammar("This is an test.\n```\nThis is an test.\n```\nhttps://example.org");
        assert!(r.contains("Line 1"));
        assert!(!r.contains("Line 3"));
        assert!(r.contains("Skipped 4"))
    }
}
