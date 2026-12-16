const stripOuter = s => {
  let t = String(s ?? '').trim();
  while (t.length > 1 && '\'"`'.includes(t[0]) && t[0] === t[t.length - 1]) t = t.slice(1, -1).trim();
  return t;
};

const evalExpr = src => {
  const s = src.replace(/\s+/g, '');
  if (!s || /[^0-9.+\-*/()]/.test(s)) return NaN;
  let i = 0;
  const num = () => {
    const m = /^(?:\d+\.?\d*|\.\d+)/.exec(s.slice(i));
    if (!m) return NaN;
    i += m[0].length;
    return Number(m[0]);
  };
  const factor = () => {
    if (s[i] === '+' || s[i] === '-') return (s[i++] === '-' ? -1 : 1) * factor();
    if (s[i] === '(') { i++; const v = expr(); return s[i++] === ')' ? v : NaN; }
    return num();
  };
  const term = () => {
    let v = factor();
    while (s[i] === '*' || s[i] === '/') { const op = s[i++], r = factor(); v = op === '*' ? v * r : r === 0 ? NaN : v / r; }
    return v;
  };
  const expr = () => {
    let v = term();
    while (s[i] === '+' || s[i] === '-') v += (s[i++] === '+' ? 1 : -1) * term();
    return v;
  };
  const v = expr();
  return i === s.length && Number.isFinite(v) ? v : NaN;
};

const parseEq = src => {
  const parts = src.split(/[;,\n]+/).map(s => s.trim()).filter(Boolean);
  if (!parts.length || /[<>!]|==/.test(src)) return null;
  let val = null, varName = null;
  for (const p of parts) {
    const sides = p.split('=').map(s => s.trim());
    if (sides.some(s => !s)) return null;
    let hasNum = false;
    for (const s of sides) {
      if (/^[a-zA-Z_]\w*$/.test(s)) {
        if (varName && varName !== s) return null;
        varName = s;
      } else {
        const n = evalExpr(s);
        if (Number.isNaN(n) || (val !== null && Math.abs(val - n) > 1e-9)) return null;
        val = n;
        hasNum = true;
      }
    }
    if (!hasNum) return null;
  }
  return val === null ? null : { val, varName };
};

const tokCmd = src => {
  const out = [];
  for (let i = 0; i < src.length;) {
    while (i < src.length && /\s/.test(src[i])) i++;
    if (i >= src.length) break;
    let v = '', q = false, quote = '';
    while (i < src.length && (quote || !/\s/.test(src[i]))) {
      const c = src[i++];
      if (quote) { if (c === quote) quote = ''; else v += c; }
      else if (c === "'" || c === '"') { quote = c; q = true; }
      else v += c;
    }
    if (quote) return null;
    out.push({ v, q });
  }
  return out;
};

const segs = toks => {
  const res = [];
  let stop = false;
  for (let i = 1; i < toks.length; i++) {
    const t = toks[i];
    if (!stop && !t.q && t.v === '--') { stop = true; res.push(['P', '--']); continue; }
    if (!stop && !t.q && t.v[0] === '-' && t.v.length > 1) {
      if (res.length && res[res.length - 1][0] === 'F') res[res.length - 1][1].push(t.v);
      else res.push(['F', [t.v]]);
    } else res.push(['P', t.v]);
  }
  return res;
};

const normFlags = (arr, other) => {
  const singles = new Set(other.filter(f => /^-[a-zA-Z]$/.test(f)));
  const out = [];
  for (const f of arr) {
    if (/^-[a-zA-Z]{2,}$/.test(f) && [...f.slice(1)].every(c => singles.has('-' + c))) {
      for (const c of f.slice(1)) out.push('-' + c);
    } else out.push(f);
  }
  return out.sort();
};

const matchCmd = (kt, at) => {
  if (!kt || !at || kt.length < 2 || at.length < 2 || kt[0].q || at[0].q || kt[0].v !== at[0].v) return false;
  const ks = segs(kt), as = segs(at);
  if (ks.length !== as.length || !ks.some(s => s[0] === 'F')) return false;
  return ks.every((s, i) => {
    if (s[0] !== as[i][0]) return false;
    if (s[0] === 'P') return s[1] === as[i][1];
    const a = normFlags(s[1], as[i][1]), b = normFlags(as[i][1], s[1]);
    return a.length === b.length && a.every((v, j) => v === b[j]);
  });
};

export function score(expected, answer) {
  const keys = String(expected ?? '').split(';').map(stripOuter).filter(Boolean);
  const ans = stripOuter(answer);
  if (keys.some(k => k === ans)) return { exact: true, semantic: true };
  const aEq = parseEq(ans), aTok = tokCmd(ans);
  const semantic = keys.some(k => {
    const kEq = parseEq(k);
    if (kEq && aEq && Math.abs(kEq.val - aEq.val) <= 1e-9 && (!kEq.varName || kEq.varName === aEq.varName)) return true;
    return matchCmd(tokCmd(k), aTok);
  });
  return { exact: false, semantic };
}

export function selftest() {
  const cases = [
    ['"42"', '42', true, true],
    ['ls -a', '`ls -a`', true, true],
    ['a; b', "'b'", true, true],
    ['42', '40 + 2', false, true],
    ['42', 'x = 21 * 2', false, true],
    ['x = 5', '5 = x', false, true],
    ['ls -a -l', 'ls -l -a', false, true],
    ['ls -a -l', 'ls -la', false, true],
    ['42', '43', false, false],
    ['42', '40 + 2 = 41', false, false],
    ['42', 'x = 42; x = 43', false, false],
    ['x = 5', 'y = 5', false, false],
    ['42', 'not 42', false, false],
    ['ls -a', 'rm -a', false, false],
    ['ls -a', 'ls -a -l', false, false],
    ['tar -f a -c b', 'tar -c a -f b', false, false],
    ['find -name', 'find -mean', false, false]
  ];
  for (const [e, a, ex, sem] of cases) {
    const r = score(e, a);
    if (r.exact !== ex || r.semantic !== sem) throw new Error(`Fail ${e} vs ${a}: ${JSON.stringify(r)}`);
  }
  return true;
}
