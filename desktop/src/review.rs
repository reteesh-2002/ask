// A single contiguous change, retaining unchanged middle lines if edits are disjoint.
pub fn change<'a>(before: &'a str, after: &'a str) -> Option<(&'a str, &'a str)> {
    if before == after || after.trim().is_empty() {
        return None;
    }
    let mut a = before.split_inclusive('\n').peekable();
    let mut b = after.split_inclusive('\n').peekable();
    let mut start = 0;
    while a.peek().is_some() && a.peek() == b.peek() {
        start += a.next()?.len();
        b.next();
    }
    let tail = before[start..]
        .split_inclusive('\n')
        .rev()
        .zip(after[start..].split_inclusive('\n').rev())
        .take_while(|(x, y)| x == y)
        .map(|(x, _)| x.len())
        .sum::<usize>();
    Some((
        &before[start..before.len() - tail],
        &after[start..after.len() - tail],
    ))
}
#[test]
fn boundaries() {
    assert_eq!(change("a\n猫\nc", "a\n新\nc"), Some(("猫\n", "新\n")));
    assert_eq!(change("a\n", "a\nb"), Some(("", "b")));
    assert_eq!(change("a", "a"), None);
    assert_eq!(change("a", " "), None);
}
