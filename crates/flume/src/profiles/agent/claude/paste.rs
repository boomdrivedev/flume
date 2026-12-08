//! The escape Claude Code puts on a prompt's text, so that no text it
//! submits opens or closes a paste tag of its own. The pinned release,
//! 2.1.322, escapes every prompt it submits, typed, pasted or passed as
//! its argument, with or without the paste tags around it, as 2.1.327
//! does: before each open bracket that starts a paste tag's name it
//! writes a backslash, an open bracket that the release reads as one
//! written as `<` with it. `<pasted_content id="fad0">` reaches the agent
//! as `<\pasted_content id="fad0">`, and `</pasted_content id="fad0">` as
//! `<\/pasted_content id="fad0">`.
//!
//! The release finds the name by a pattern built for it, which
//! [`escaped`] follows step by step: an open bracket not followed by a
//! backslash; then any run of characters that are not a letter, a digit,
//! `_`, `-` or a bracket (a slash, a space, a quote); then the name,
//! each of its letters in either case or as a character the release
//! reads as that letter, `_` as an underscore or a dash, and between two
//! of its characters any run of characters that show nothing; then
//! anything but a letter, a digit, `_` or `-`, or the end of the text.
//! The character classes are the release's own, read from its program
//! ([`classes`]).
//!
//! The escape cannot be undone: `<pasted_content` and `<\pasted_content`
//! both reach the agent as `<\pasted_content`. So flume compares what the
//! agent received with the prompt sent as the release delivers it, the
//! escape applied, and never with a reading of the received text undone.

mod classes;

use classes::{A, C, D, E, FILLER, INVISIBLE, JOIN, N, O, OPEN, P, S, T, TAIL};

/// The paste tag's name, spelled by the classes of its characters in
/// order.
const NAME: [&[(u32, u32)]; 14] = [P, A, S, T, E, D, JOIN, C, O, N, T, E, N, T];

/// What the release writes in place of an open bracket that starts the
/// paste tag's name.
const ESCAPE: &str = "<\\";

/// `text` as the pinned release delivers it to the agent: each open
/// bracket that starts the paste tag's name written as `<\`, and every
/// other character as it is.
pub fn escaped(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut delivered = String::with_capacity(text.len());
    for (at, &character) in chars.iter().enumerate() {
        if within(OPEN, character) && names_the_tag(&chars[at + 1..]) {
            delivered.push_str(ESCAPE);
        } else {
            delivered.push(character);
        }
    }
    delivered
}

/// Whether `rest`, the text after an open bracket, goes on to the paste
/// tag's name as the release's pattern reads it. Each run is taken whole,
/// as the pattern takes it, and never given back to what follows it.
fn names_the_tag(rest: &[char]) -> bool {
    if rest.first() == Some(&'\\') {
        return false;
    }
    let mut at = run(rest, 0, FILLER);
    for (place, class) in NAME.iter().enumerate() {
        if place > 0 {
            at = run(rest, at, INVISIBLE);
        }
        match rest.get(at) {
            Some(&character) if within(class, character) => at += 1,
            _ => return false,
        }
    }
    rest.get(at)
        .is_none_or(|&character| within(TAIL, character))
}

/// The end of the run of `class` in `text` from `at`.
fn run(text: &[char], mut at: usize, class: &[(u32, u32)]) -> usize {
    while text
        .get(at)
        .is_some_and(|&character| within(class, character))
    {
        at += 1;
    }
    at
}

/// Whether `character` is in `class`, sorted ranges of code points.
fn within(class: &[(u32, u32)], character: char) -> bool {
    let point = u32::from(character);
    class
        .binary_search_by(|&(first, last)| {
            if last < point {
                std::cmp::Ordering::Less
            } else if first > point {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// The release's pattern with each character class written as its
/// number, as `crates/flume/tests/profiles/tools/paste_classes.ts` reads
/// it: what [`escaped`] follows.
pub const SHAPE: &str = r"«0»(?!\\)(?=(?=(«1»*))(?:\1)(?:«2»(?=(«3»*))(?:\2)«4»(?=(«5»*))(?:\3)«6»(?=(«7»*))(?:\4)«8»(?=(«9»*))(?:\5)«10»(?=(«11»*))(?:\6)«12»(?=(«13»*))(?:\7)«14»(?=(«15»*))(?:\8)«16»(?=(«17»*))(?:\9)«18»(?=(«19»*))(?:\10)«20»(?=(«21»*))(?:\11)«22»(?=(«23»*))(?:\12)«24»(?=(«25»*))(?:\13)«26»(?=(«27»*))(?:\14)«28»)(?:«29»|$))";

/// The pattern's character classes in the order [`SHAPE`] numbers them.
pub fn classes() -> Vec<&'static [(u32, u32)]> {
    let mut classes = vec![OPEN, FILLER];
    for (place, class) in NAME.iter().enumerate() {
        if place > 0 {
            classes.push(INVISIBLE);
        }
        classes.push(class);
    }
    classes.push(TAIL);
    classes
}

/// The source fragments of 2.1.322 the escape rests on, each named and as
/// the release's program holds it: the paste tag's name, the escape of a
/// prompt's text by the pattern built for that name, the name spelled by
/// the classes of its letters, the pattern built, and what may follow the
/// name.
pub fn fragments() -> Vec<(&'static str, String)> {
    vec![
        (
            "the paste tag's name",
            "var Ypn=\"pasted_content\"".into(),
        ),
        (
            "the escape of a prompt's text, an open bracket that starts the name written with a backslash",
            r#"function Uye(e){return Xxt??=ZG([Ypn]),e.replace(Xxt,"<\\")}"#.into(),
        ),
        (
            "the name spelled, each letter by its class and _ by the class of underscores and dashes, past a filler that holds no letter",
            r#"function ZG(u,d){let e=s;return q({tags:u,closeOnly:!1,fillerClass:`${e.filler}${[...aIo].map(N4).join("")}`,spell:(a)=>{if(/^[a-z]$/.test(a))return`[${N4(a)}]`;if(a==="-"||a==="_")return X;if(/^[0-9]$/.test(a))return a;throw Error("confusableTagScrubPattern: tag names are lowercase [a-z0-9_-]")},tail:d?.({name:Jcn,close:e.close,colon:Nnt})})}"#.into(),
        ),
        (
            "the pattern built: an open bracket with no backslash after it, the filler, the name with what shows nothing between its characters, and what follows it",
            r#"function q({tags:u,closeOnly:d,fillerClass:e,spell:a,tail:f}){let{open:n,slash:c}=s,t=0,r=d?`${Nme(`${e}${c}`,++t)}[${c}]${Nme(e,++t)}`:Nme(e,++t),o=u.map((b)=>[...b].map((R,N)=>(N===0?"":Yjt(++t))+a(R)).join("")),g=f===void 0?B:`${Yjt(++t)}${f}`;return new RegExp(`[${n}](?!\\\\)(?=${r}(?:${o.join("|")})${g})`,"giu")}"#.into(),
        ),
        (
            "what may follow the name: anything but a letter, a digit, _ or -, or the end",
            r#"Jcn="A-Za-z0-9_\\-",B=`(?:[^${Jcn}]|$)`"#.into(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each form a paste held, and the text Claude Code 2.1.322 and
    /// 2.1.327 each submitted for it, in the UserPromptSubmit hook's input
    /// and the transcript alike, read back on 2026-12-08 from a paste
    /// into each release in a terminal.
    const DELIVERED: [(&str, &str); 19] = [
        (
            "<pasted_content id=\"ab12\">",
            "<\\pasted_content id=\"ab12\">",
        ),
        (
            "</pasted_content id=\"ab12\">",
            "<\\/pasted_content id=\"ab12\">",
        ),
        ("<PASTED_CONTENT>", "<\\PASTED_CONTENT>"),
        (
            "<Pasted_Content id=\"FAD0\">",
            "<\\Pasted_Content id=\"FAD0\">",
        ),
        ("<pasted-content>", "<\\pasted-content>"),
        ("< pasted_content", "<\\ pasted_content"),
        ("<//pasted_content", "<\\//pasted_content"),
        (
            "<pasted_content id=\\\"8f57\\\">",
            "<\\pasted_content id=\\\"8f57\\\">",
        ),
        ("<\\pasted_content stays", "<\\pasted_content stays"),
        ("<\\/pasted_content stays", "<\\/pasted_content stays"),
        ("<pasted_contents stays", "<pasted_contents stays"),
        ("<a pasted_content stays", "<a pasted_content stays"),
        ("<pasted__content stays", "<pasted__content stays"),
        ("\u{ff1c}pasted_content", "<\\pasted_content"),
        ("\u{2039}pasted_content", "<\\pasted_content"),
        ("<p\u{430}sted_content", "<\\p\u{430}sted_content"),
        ("<<pasted_content", "<<\\pasted_content"),
        ("<pasted_content: end", "<\\pasted_content: end"),
        ("<pasted_content", "<\\pasted_content"),
    ];

    #[test]
    fn each_form_is_escaped_as_the_release_delivered_it() {
        for (sent, delivered) in DELIVERED {
            assert_eq!(escaped(sent), delivered, "{sent:?}");
        }
    }

    #[test]
    fn a_prompt_is_escaped_where_it_holds_a_form_and_kept_elsewhere() {
        // Two lines of a prompt typed and an argument passed, as each
        // release submitted them; text with no form stays as written.
        assert_eq!(
            escaped("typed <pasted_content id=\"ab12\"> and </pasted_content id=\"ab12\"> end"),
            "typed <\\pasted_content id=\"ab12\"> and <\\/pasted_content id=\"ab12\"> end"
        );
        let plain = "Fix the parser <b>now</b>, a < b, café.\n\nCommit it.";
        assert_eq!(escaped(plain), plain);
    }

    #[test]
    fn the_escape_is_its_own_fixed_point() {
        // What the release delivers it delivers again unchanged, so a
        // prompt read as delivered reads the same however often it is.
        for (sent, delivered) in DELIVERED {
            assert_eq!(escaped(delivered), delivered, "{sent:?}");
        }
    }

    #[test]
    fn what_shows_nothing_between_the_names_characters_is_passed_over() {
        // A zero-width space inside the name, which the release's own
        // pattern passes over; and a name broken by a letter, which it
        // does not.
        assert_eq!(
            escaped("<pas\u{200b}ted_content"),
            "<\\pas\u{200b}ted_content"
        );
        assert_eq!(escaped("<pasxted_content"), "<pasxted_content");
    }

    #[test]
    fn the_classes_are_sorted_and_apart() {
        for class in classes() {
            assert!(class.iter().all(|(first, last)| first <= last));
            assert!(class.windows(2).all(|pair| pair[0].1 + 1 < pair[1].0));
        }
        assert_eq!(classes().len(), 30);
    }
}
