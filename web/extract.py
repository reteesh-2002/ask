# web/extract.py
from html.parser import HTMLParser
import re

SKIP = {"script", "style", "nav", "head", "template", "noscript"}
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}
BLOCK = {"p", "div", "li", "section", "article", "blockquote", "pre", "h1", "h2", "h3", "h4", "h5", "h6"}
CTRL_RE = re.compile(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]")
HIDE_RE = re.compile(r"(?:display\s*:\s*none|visibility\s*:\s*hidden)", re.I)
WORD_RE = re.compile(r"\w+")

class _Parser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.stack, self.buf, self.paras = [], [], []

    def _flush(self):
        t = " ".join(CTRL_RE.sub("", "".join(self.buf)).split())
        self.buf.clear()
        if t:
            self.paras.append(t)

    def handle_starttag(self, tag, attrs):
        tag = tag.lower()
        if tag in BLOCK:
            self._flush()
        if tag in VOID:
            return
        a = {k.lower(): (v or "") for k, v in attrs}
        hid = (
            (self.stack and self.stack[-1][1])
            or tag in SKIP
            or "hidden" in a
            or a.get("aria-hidden", "").lower() == "true"
            or bool(HIDE_RE.search(a.get("style", "")))
        )
        self.stack.append((tag, hid))

    def handle_endtag(self, tag):
        tag = tag.lower()
        if tag in BLOCK:
            self._flush()
        for i in range(len(self.stack) - 1, -1, -1):
            if self.stack[i][0] == tag:
                del self.stack[i:]
                break

    def handle_data(self, data):
        if not (self.stack and self.stack[-1][1]):
            self.buf.append(data)

def extract(html: str, question: str) -> list[tuple[int, str]]:
    p = _Parser()
    p.feed(html)
    p.close()
    p._flush()
    qw = set(WORD_RE.findall(question.lower())) - {"a","the","is","of","in","and","where","what","how","when","to","are","does","do","was","for","on","it"}
    if not qw:
        return []
    scored = []
    for i, text in enumerate(p.paras):
        ov = len(qw & set(WORD_RE.findall(text.lower())))
        if ov:
            scored.append((-ov, i, text))
    scored.sort()
    return [(i, text) for _, i, text in sorted(scored[:5], key=lambda x: x[1])]
