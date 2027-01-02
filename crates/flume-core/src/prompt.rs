//! A stage's prompt, filled before it is sent
//! (a-prompt-is-filled-whole-and-never-sent-with-a-blank). Every part it
//! asks for is filled, and `{{#words}}…{{/words}}` only when there are
//! words. The one way to stop short is always given, saying it is the
//! agent's one way to ask, with the roles a stop-short may name after
//! every part the stage's repetitions share
//! (each-prompt-gives-its-agent-the-one-way-to-stop-short). The parts are
//! flume's own prompt vocabulary, not fields of the kind format
//! (flume-defines-no-field-of-the-kind-format).

use crate::parted::{Parted, AMENDMENT};
use crate::proposed::{Correlation, ProposedBy};
use flume_seams::limits::List;
use flume_seams::{
    Agent, Amendment, AmendmentHeld, AnsweringRole, ChartSession, GroupHeld, Identity, PromptPart,
};
use std::collections::BTreeMap;

const OPEN: &str = "{{#words}}";
const CLOSE: &str = "{{/words}}";

/// What the way to stop short says after the agent profile's words: that
/// it is the agent's one way to ask for what its stage needs, and that the
/// agent writes no card and no message to a person, since whoever answers
/// decides whether a question is a person's
/// (flume-tells-no-person-anything-by-itself).
pub const ONE_WAY_TO_ASK: &str = "Stopping short is your one way to ask for what your stage needs: write no card and no message to a person yourself, since whoever answers your question decides whether it is a person's.";

/// What stands between two layers of a standing prompt, the same in each
/// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
pub const LAYERS_APART: &str = "\n\n---\n\n";

/// What the prompt of an agent whose place keeps the words of its intent
/// says just before the way to stop short: how to read the intent again
/// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
pub const INTENT_AGAIN: &str = "When you are unsure what this work is for, or which of two ways serves it, run `flume intent`: it gives the words of the intent that this work serves and the claims accepted under it. Decide from what it says.";

/// The standing prompt of `layers`, in their order: each that is there byte
/// for byte as written, with [`LAYERS_APART`] between two and nothing else.
/// None where no layer is there
/// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
pub fn standing_prompt<'a>(layers: impl IntoIterator<Item = Option<&'a str>>) -> Option<String> {
    let layers: Vec<&str> = layers.into_iter().flatten().collect();
    (!layers.is_empty()).then(|| layers.join(LAYERS_APART))
}

/// The first part of a prompt that `text` asks for as a template does,
/// `words` where it opens the section of the words; none where it asks for
/// none.
pub(crate) fn part_asked(text: &str) -> Option<PromptPart> {
    PromptPart::ALL
        .into_iter()
        .find(|part| asks(text, *part))
        .or_else(|| text.contains(OPEN).then_some(PromptPart::Words))
}

/// The way to stop short as every prompt gives it: `agent`'s, filled in
/// for `identity`'s place and stage, then [`ONE_WAY_TO_ASK`]. It is the
/// same for every start of the stage
/// (each-prompt-gives-its-agent-the-one-way-to-stop-short).
pub fn way_to_stop_short(agent: &dyn Agent, identity: &Identity) -> String {
    format!("{} {ONE_WAY_TO_ASK}", agent.stop_short(identity))
}

/// The plain line over the words a stage is started again with, where its
/// prompt has no `{{words}}` to hold them.
pub const WORDS_GIVEN: &str = "These words answer what this stage asked, or say what to do now:";

/// `words` as a prompt with no `{{words}}` gives them at its end: under
/// [`WORDS_GIVEN`], whole.
pub(crate) fn unasked_words(words: Parted) -> Parted {
    let mut given = Parted::flumes(WORDS_GIVEN);
    given.then(words);
    given
}

/// The roles a stop-short of a place in `stream` may name, of every role
/// `answering` gives, the host's sources' roles declared with words of
/// what they answer: all but `own`, the place's own address where it is a
/// role's run; `stream`'s first, then every other stream's, each in its
/// addresses' order (each-prompt-gives-its-agent-the-one-way-to-stop-short).
pub(crate) fn may_name(
    answering: Vec<AnsweringRole>,
    stream: &str,
    own: Option<&str>,
) -> Vec<AnsweringRole> {
    let (mut listed, others): (Vec<AnsweringRole>, Vec<AnsweringRole>) = answering
        .into_iter()
        .filter(|role| Some(role.address.as_str()) != own)
        .partition(|role| role.stream == stream);
    listed.extend(others);
    // An agent may name whom its prompt lists, so what is offered is what its
    // start records.
    List::first(listed).into_vec()
}

/// The address a stop-short of a place in `stream` names by `to`: a role
/// alone that role of `stream`, an address as written
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
pub(crate) fn addressed(to: &str, stream: &str) -> String {
    if to.contains('/') {
        to.to_string()
    } else {
        format!("{stream}/{to}")
    }
}

/// The names `listed`, each a role's address whole, gives a stop-short of
/// a place in `stream`, as its prompt listed them, joined as a refusal
/// names them.
pub(crate) fn listed_names(listed: &[String], stream: &str) -> String {
    let names: Vec<String> = listed
        .iter()
        .map(|address| format!("`{}`", listed_name(address, stream)))
        .collect();
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// A role's address as a prompt of a place in `stream` lists it: a role
/// of `stream` by the role alone, any other stream's whole
/// (each-prompt-gives-its-agent-the-one-way-to-stop-short).
pub(crate) fn listed_name<'a>(address: &'a str, stream: &str) -> &'a str {
    match address.split_once('/') {
        Some((of, role)) if of == stream => role,
        _ => address,
    }
}

/// The roles a stop-short may name, as the prompt of a place in `stream`
/// gives them after every part its repetitions share: `agent`'s way of
/// naming one, then each name as listed with its source's words; none
/// where it lists none
/// (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
pub(crate) fn roles_text(
    listed: &[AnsweringRole],
    stream: &str,
    agent: &dyn Agent,
) -> Option<String> {
    if listed.is_empty() {
        return None;
    }
    let names: Vec<String> = listed
        .iter()
        .map(|role| {
            format!(
                "- `{}`: {}",
                listed_name(&role.address, stream),
                role.answers
            )
        })
        .collect();
    Some(format!(
        "Where your words are for one of these roles rather than for the place's recipients, {}:\n{}",
        agent.stop_short_to(),
        names.join("\n")
    ))
}

/// What a role's place's prompt says of the kinds its entry names before
/// listing them: how to launch one so its ends come back. It names
/// `flume` alone, and no program (code-outside-a-profile-names-no-tool).
pub const KINDS_WORDS: &str = "Work that must be committed, or that runs past one turn, launch as a place of one of these kinds, by `flume launch` in the repository the work is in, naming no recipient, so its ends come back to you here:";

/// The kinds a role's entry names as its prompt gives them after the
/// roles a stop-short may name: [`KINDS_WORDS`], then each kind with the
/// words of when it serves, in the kinds' order; none where it names
/// none (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
pub(crate) fn kinds_text(kinds: &BTreeMap<String, String>) -> Option<String> {
    if kinds.is_empty() {
        return None;
    }
    let named: Vec<String> = kinds
        .iter()
        .map(|(kind, words)| format!("- `{kind}`: {words}"))
        .collect();
    Some(format!(
        "{KINDS_WORDS}
{}",
        named.join(
            "
"
        )
    ))
}

/// What a prompt gives after every part its starts share: the roles a
/// stop-short of a place in `stream` may name, then the kinds a role's
/// entry names, each where there is any, joined by one blank line
/// (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
pub(crate) fn after_roles(
    listed: &[AnsweringRole],
    kinds: &BTreeMap<String, String>,
    stream: &str,
    agent: &dyn Agent,
) -> Option<String> {
    let parts: Vec<String> = [roles_text(listed, stream, agent), kinds_text(kinds)]
        .into_iter()
        .flatten()
        .collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

/// What the amendments of a unit's words that a prompt or an answer ends
/// with are said to be, before the first of them.
pub const AMENDED: &str = "The words of this unit changed after its work started. Each amendment below gives the unit's new words, whole, in place of those it had, and what to change in the work. Where two amendments differ, the later one stands.";

/// One amendment whole, as an agent reads it: the unit's new words, what to
/// change, and each claim with the version that it replaces.
pub(crate) fn amendment_text(of: &Amendment) -> String {
    let claims: Vec<String> = of
        .claims
        .iter()
        .map(|of| format!("- `{}` in place of `{}`", of.claim, of.replaces))
        .collect();
    format!(
        "Amendment {}\n\nThe unit's new words:\n\n{}\n\nWhat to change:\n\n{}\n\nThe claims that changed:\n{}",
        of.id,
        of.words,
        of.change,
        claims.join("\n")
    )
}

/// What a prompt or an answer ends with where its agent lacks `amendments`:
/// [`AMENDED`], then each whole, in their order; none where it lacks none.
pub(crate) fn amendments_text(amendments: &[&AmendmentHeld]) -> Option<Parted> {
    if amendments.is_empty() {
        return None;
    }
    let whole = amendments.iter().map(|of| {
        let of = &of.amendment;
        Parted::of(AMENDMENT, Some(&of.id), amendment_text(of))
    });
    Parted::joined(
        std::iter::once(Parted::flumes(AMENDED)).chain(whole),
        "\n\n",
    )
}

/// What the agent of an elaboration is told of its answers: that none ends
/// the talk, and where it hears of an accept and of a drop
/// (an-elaboration-stays-open-until-it-is-closed).
fn elaboration_text(by: &ProposedBy) -> String {
    let id = by.named();
    format!(
        " This is the elaboration {id}: no answer of the person's ends it. It goes on in this session, after each accept, send back and drop, until {id} is closed. An accept or a drop wakes nobody; the next words that reach you begin with it."
    )
}

/// The words a stage that proposes is given after its own text and before
/// the way to stop short: what names each claim it proposes, and
/// that flume then waits on the person's round on them and brings
/// a send back to this session with the person's notes; in an
/// `elaboration`, that the talk goes on until that is closed
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
pub(crate) fn proposing_text(by: &ProposedBy, elaboration: bool) -> String {
    let origin = &by.origin;
    let (names, on, answer) = match &by.correlation {
        None => (
            format!("This stage proposes claims under the origin {origin}: name that origin on each claim you propose."),
            format!("on {origin}"),
            "under the same origin",
        ),
        Some(of) => (
            format!("This stage proposes claims. {}", by_variable(of, origin)),
            format!("on {}", of.id),
            "the same way",
        ),
    };
    let goes_on = match elaboration {
        true => elaboration_text(by),
        false => String::new(),
    };
    format!(
        "{names} Once you have proposed them and are done, flume waits on the person's round {on}, keeping this session; where the person sends your proposal back, flume brings the send back to this session with the person's notes, and you answer each note with a new version {answer}.{goes_on}"
    )
}

/// The words that tell an agent whose store of claims takes a correlation id
/// how each claim it proposes is named, and that the store refuses `origin`
/// beside it.
fn by_variable(of: &Correlation, origin: &str) -> String {
    format!(
        "`{}` of your environment names each claim that you propose: give none the origin {origin}, which the store of claims refuses beside it.",
        of.variable
    )
}

/// The words a talk is given at the same place where its place keeps an
/// origin: what names a claim it proposes, how it learns of the person's
/// answers while it goes on, and that the talk, once its
/// caller finishes it, waits on the person's round while one still waits;
/// in an `elaboration`, that it goes on until that is closed
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn talk_text(by: &ProposedBy, elaboration: bool) -> String {
    let origin = &by.origin;
    let (names, answer) = match &by.correlation {
        None => (
            format!("A claim that you propose names the origin {origin}."),
            "under the same origin",
        ),
        Some(of) => (by_variable(of, origin), "the same way"),
    };
    let end = match elaboration {
        true => elaboration_text(by),
        false => format!(
            " An accept or a drop wakes nobody; the next words that reach you begin with it. Where one still waits once this talk is finished, flume waits on the person's round on {}, keeping this session; where the person sends your proposal back, flume then brings the send back to this session in the same way.",
            by.named()
        ),
    };
    format!(
        "{names} While this talk goes on, a round that the person ends with a send back reaches you as a message with their notes, and you answer each note with a new version {answer}.{end}"
    )
}

/// What `{{group}}` renders for a repetition: its group's number and
/// title, `Group <n>. <title>`, and its tasks' lines as the change gives
/// them; for the tasks above every heading, a group with neither, words
/// naming them so; and for a repetition with no group, words saying every
/// task is ticked, that the words below say what to fix, and that the
/// fix is recorded as a new task ticked
/// (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
pub(crate) fn group_text(group: Option<&GroupHeld>) -> String {
    let Some(group) = group else {
        return "There is no task group for you: every task of the change is ticked. The words below say what to fix; record the fix as a new task in the change, ticked.".into();
    };
    let heading = match (&group.number, &group.title) {
        (Some(number), Some(title)) => format!("Group {number}. {title}"),
        (Some(number), None) => format!("Group {number}."),
        (None, Some(title)) => format!("Group {title}"),
        (None, None) => "The tasks above every heading of the change".into(),
    };
    let tasks: Vec<String> = group.tasks.iter().map(|task| format!("- {task}")).collect();
    format!("{heading}\n\n{}", tasks.join("\n"))
}

/// A task group named in a line, as status, an end's notice and a
/// person's form give it: `group <n>. <title>`, or for the tasks above
/// every heading words naming them so.
pub fn group_name(number: Option<&str>, title: Option<&str>) -> String {
    match (number, title) {
        (Some(number), Some(title)) => format!("group {number}. {title}"),
        (Some(number), None) => format!("group {number}"),
        (None, Some(title)) => format!("group {title}"),
        (None, None) => "the tasks above every heading".into(),
    }
}

/// The path of a repeating stage's notes in the place's own folder,
/// which `{{notes}}` renders. flume names it and never creates, reads or
/// removes what is there, and it goes with the folder
/// (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
pub(crate) fn notes_path(folder: &str, stage: &str) -> String {
    format!("{folder}/notes/{stage}.md")
}

/// What `{{session}}` and `{{file}}` render for a session of a statechart
/// kind's stage: its number within its entry, and the file its rule gave
/// it; nothing for a simple kind's stage, or for a session given no file,
/// so a prompt or a path naming either there is refused as asking for a
/// part with nothing to fill it
/// (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
pub(crate) fn session_part(part: PromptPart, session: Option<&ChartSession>) -> Option<String> {
    let session = session?;
    match part {
        PromptPart::Session => Some(session.n.to_string()),
        PromptPart::File => session.file.clone(),
        _ => None,
    }
}

/// Whether `template` asks for `part` bare.
pub(crate) fn asks(template: &str, part: PromptPart) -> bool {
    template.contains(&format!("{{{{{}}}}}", part.name()))
}

/// What `template` holds before the `{{needs}}` it ends with on a line of
/// its own; none where it ends otherwise.
pub(crate) fn before_last_needs(template: &str) -> Option<&str> {
    let before = template.trim_end().strip_suffix("{{needs}}")?;
    before.ends_with('\n').then(|| before.trim_end())
}

/// The template with every part filled by `fill`, or the first part it
/// asks for with nothing to fill it
/// (a-prompt-is-filled-whole-and-never-sent-with-a-blank). `own` gives the
/// template's own text its source.
pub(crate) fn render(
    template: &str,
    own: impl Fn(&str) -> Parted,
    fill: impl Fn(PromptPart) -> Option<Parted>,
) -> Result<Parted, PromptPart> {
    let words = fill(PromptPart::Words);
    let mut sectioned = String::new();
    let mut rest = template;
    while let Some(open) = rest.find(OPEN) {
        sectioned.push_str(&rest[..open]);
        let after = &rest[open + OPEN.len()..];
        let Some(close) = after.find(CLOSE) else {
            sectioned.push_str(&rest[open..]);
            rest = "";
            break;
        };
        if words.is_some() {
            sectioned.push_str(&after[..close]);
        }
        rest = &after[close + CLOSE.len()..];
    }
    sectioned.push_str(rest);

    let mut text = Parted::default();
    let mut rest = sectioned.as_str();
    while let Some(open) = rest.find("{{") {
        text.push(own(&rest[..open]));
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            text.push(own(&rest[open..]));
            rest = "";
            break;
        };
        let name = &after[..close];
        match PromptPart::named(name) {
            Some(part) => text.push(fill(part).ok_or(part)?),
            None => text.push(own(&rest[open..open + 2 + close + 2])),
        }
        rest = &after[close + 2..];
    }
    text.push(own(rest));
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::Policy;

    /// The text that `template` renders, whatever its parts came from.
    fn render(
        template: &str,
        fill: impl Fn(PromptPart) -> Option<String>,
    ) -> Result<String, PromptPart> {
        let filled = |part| fill(part).map(Parted::flumes);
        super::render(template, |text| Parted::flumes(text), filled).map(|text| text.text)
    }

    fn fill(words: Option<&str>) -> impl Fn(PromptPart) -> Option<String> + '_ {
        move |part| match part {
            PromptPart::Brief => Some("the brief, whole".into()),
            PromptPart::Words => words.map(str::to_string),
            PromptPart::Needs => Some("stop short so".into()),
            _ => None,
        }
    }

    #[test]
    fn the_layers_stand_in_their_order() {
        // The standing-prompt spec's "Four layers" and "Fewer layers": each
        // layer byte for byte as written, one separator between two, and
        // one that nobody gives left out with its separator
        // (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
        let layers = [
            "# Goals\n\nEach page is quick.\n",
            "Checkout is quick",
            "Work on {{brief}} alone.",
            "Be brief.",
        ];
        assert_eq!(
            standing_prompt(layers.map(Some)).as_deref(),
            Some(
                "# Goals\n\nEach page is quick.\n\n\n---\n\nCheckout is quick\n\n---\n\nWork on {{brief}} alone.\n\n---\n\nBe brief."
            )
        );
        assert_eq!(
            standing_prompt([None, Some(layers[1]), None, Some(layers[3])]).as_deref(),
            Some("Checkout is quick\n\n---\n\nBe brief.")
        );
        assert_eq!(
            standing_prompt([None, None, Some(layers[2]), None]).as_deref(),
            Some(layers[2])
        );
        assert_eq!(standing_prompt([None, None, None, None]), None);
    }

    #[test]
    fn a_text_that_asks_for_a_part() {
        for (text, part) in [
            ("on {{branch}}", Some(PromptPart::Branch)),
            ("{{#words}}again{{/words}}", Some(PromptPart::Words)),
            ("{{other}} and {{ branch }}", None),
            ("plain", None),
        ] {
            assert_eq!(part_asked(text), part, "{text}");
        }
    }

    #[test]
    fn a_sessions_parts() {
        // A session's number and its rule's file fill a prompt that names
        // both; a simple kind's stage, which has no session, refuses it as
        // asking for a part with nothing to fill it.
        let session = ChartSession {
            command: vec![],
            stage: "stages.test".into(),
            entry: 2,
            n: 3,
            file: Some("personas/c.md".into()),
            declared: flume_seams::Stage {
                name: "stages.test#2/3".into(),
                prompt: String::new(),
                policy: Policy::Auto,
                deliverables: vec![],
                agents: vec![],
                quiet_limit: None,
                send_back_to: None,
                send_back_limit: None,
                makes: vec![],
                repeats: false,
                hibernates: false,
                standing: None,
                context: None,
            },
        };
        let template = "Session {{session}} tests {{file}}.";
        assert_eq!(
            render(template, |part| session_part(part, Some(&session))),
            Ok("Session 3 tests personas/c.md.".into())
        );
        assert_eq!(
            render(template, |part| session_part(part, None)),
            Err(PromptPart::Session)
        );
        assert_eq!(
            render("{{file}}", |part| session_part(
                part,
                Some(&ChartSession {
                    file: None,
                    ..session.clone()
                })
            )),
            Err(PromptPart::File),
            "a session its stage's entries gave no file"
        );
        assert_eq!(PromptPart::named("session"), Some(PromptPart::Session));
        assert_eq!(PromptPart::named("file"), Some(PromptPart::File));
    }

    #[test]
    fn every_part_asked_for_is_filled() {
        assert_eq!(
            render("{{brief}} / {{needs}}", fill(None)),
            Ok("the brief, whole / stop short so".into())
        );
    }

    #[test]
    fn a_words_section_renders_only_with_words() {
        let template = "a{{#words}} [{{words}}]{{/words}} b";
        assert_eq!(render(template, fill(None)), Ok("a b".into()));
        assert_eq!(render(template, fill(Some("w"))), Ok("a [w] b".into()));
    }

    #[test]
    fn a_part_with_nothing_to_fill_it_is_named() {
        assert_eq!(
            render("{{brief}} {{words}}", fill(None)),
            Err(PromptPart::Words)
        );
        assert_eq!(render("{{change}}", fill(None)), Err(PromptPart::Change));
    }

    #[test]
    fn the_group_renders_its_number_title_and_tasks() {
        let group = GroupHeld {
            index: 1,
            number: Some("2".into()),
            title: Some("Task groups".into()),
            tasks: vec!["2.1 add the groups".into(), "2.2 read them".into()],
        };
        let text = group_text(Some(&group));
        assert_eq!(
            text,
            "Group 2. Task groups\n\n- 2.1 add the groups\n- 2.2 read them"
        );
        let fill = |part| match part {
            PromptPart::Group => Some(text.clone()),
            _ => None,
        };
        assert_eq!(
            render("Build it.\n\n{{group}}", fill),
            Ok(format!("Build it.\n\n{text}"))
        );
        let above = GroupHeld {
            tasks: vec!["do first".into()],
            ..GroupHeld::default()
        };
        assert_eq!(
            group_text(Some(&above)),
            "The tasks above every heading of the change\n\n- do first"
        );
    }

    #[test]
    fn a_repetition_with_no_group_is_told_every_task_is_ticked() {
        let text = group_text(None);
        assert!(
            text.contains("every task of the change is ticked"),
            "{text}"
        );
        assert!(text.contains("a new task"), "{text}");
        assert!(text.contains("words below"), "{text}");
    }

    #[test]
    fn the_notes_are_named_in_the_places_folder() {
        assert_eq!(
            notes_path("/host/state/flume/r%places%change--plan", "code"),
            "/host/state/flume/r%places%change--plan/notes/code.md"
        );
        let fill = |part| match part {
            PromptPart::Notes => Some(notes_path("/f", "code")),
            _ => None,
        };
        assert_eq!(
            render("Read {{notes}} first.", fill),
            Ok("Read /f/notes/code.md first.".into())
        );
        assert_eq!(render("{{notes}}", |_| None), Err(PromptPart::Notes));
        assert_eq!(render("{{group}}", |_| None), Err(PromptPart::Group));
    }

    fn role(address: &str, answers: &str) -> AnsweringRole {
        AnsweringRole {
            address: address.into(),
            stream: flume_seams::stream_of(address).into(),
            answers: answers.into(),
        }
    }

    fn agent() -> flume_fakes::FakeAgent {
        let host = std::sync::Arc::new(flume_fakes::FakeHost::default());
        flume_fakes::FakeAgent::new(std::sync::Arc::new(flume_fakes::FakeTerminal::new(host)))
    }

    #[test]
    fn the_roles_listed_are_the_streams_first_then_every_others_but_its_own() {
        let answering = vec![
            role("east/design", "design"),
            role("east/ops", "east's systems"),
            role("north/ops", "north's systems"),
            role("west/ops", "west's systems"),
        ];
        let addresses = |listed: Vec<AnsweringRole>| -> Vec<String> {
            listed.into_iter().map(|role| role.address).collect()
        };
        assert_eq!(
            addresses(may_name(answering.clone(), "west", None)),
            ["west/ops", "east/design", "east/ops", "north/ops"]
        );
        assert_eq!(
            addresses(may_name(answering, "east", Some("east/ops"))),
            ["east/design", "north/ops", "west/ops"]
        );
        assert_eq!(listed_name("east/ops", "east"), "ops");
        assert_eq!(listed_name("west/ops", "east"), "west/ops");
    }

    /// proposing-stages' "The words of a stage that proposes".
    #[test]
    fn the_words_of_an_elaboration_say_that_it_goes_on() {
        const ID: &str = "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35";
        let by = ProposedBy {
            origin: format!("elaboration:acme/{ID}"),
            correlation: Some(Correlation {
                id: ID.into(),
                variable: "BOOM_CORRELATION".into(),
            }),
        };
        for text in [proposing_text, talk_text] {
            let goes_on = text(&by, true);
            for words in [
                &format!("until {ID} is closed"),
                "no answer of the person's ends it",
                "An accept or a drop wakes nobody; the next words that reach you begin with it.",
            ] {
                assert!(goes_on.contains(words), "{words:?} in {goes_on}");
            }
            let alone = text(&by, false);
            assert!(!alone.contains("is closed"), "{alone}");
        }
    }

    #[test]
    fn the_list_names_each_role_with_its_words_or_is_none() {
        let agent = agent();
        assert_eq!(roles_text(&[], "east", &agent), None);
        let text = roles_text(
            &[
                role("east/ops", "east's systems"),
                role("west/ops", "west's systems"),
            ],
            "east",
            &agent,
        )
        .expect("a list");
        assert!(text.contains(&agent.stop_short_to()), "{text}");
        assert!(
            text.ends_with("\n- `ops`: east's systems\n- `west/ops`: west's systems"),
            "{text}"
        );
    }

    #[test]
    fn the_kinds_a_role_launches_follow_the_roles() {
        let agent = agent();
        let kinds = BTreeMap::from([
            ("fix".to_string(), "a failing landing or check".to_string()),
            (
                "change".to_string(),
                "a change a design asks for".to_string(),
            ),
        ]);
        assert_eq!(kinds_text(&BTreeMap::new()), None);
        assert_eq!(
            kinds_text(&kinds).as_deref(),
            Some(
                format!(
                    "{KINDS_WORDS}\n- `change`: a change a design asks for\n- `fix`: a failing landing or check"
                )
                .as_str()
            )
        );
        let roles = [role("east/design", "design")];
        let roles_only = roles_text(&roles, "east", &agent).expect("a list");
        assert_eq!(
            after_roles(&roles, &kinds, "east", &agent),
            Some(format!(
                "{roles_only}\n\n{}",
                kinds_text(&kinds).expect("the kinds")
            )),
            "the kinds after the roles"
        );
        assert_eq!(
            after_roles(&[], &kinds, "east", &agent),
            kinds_text(&kinds),
            "the kinds where no role is listed"
        );
        assert_eq!(
            after_roles(&roles, &BTreeMap::new(), "east", &agent),
            Some(roles_only),
            "the roles where the entry names no kind"
        );
        assert_eq!(after_roles(&[], &BTreeMap::new(), "east", &agent), None);
    }

    #[test]
    fn the_way_to_stop_short_says_it_is_the_one_way_to_ask() {
        let agent = agent();
        let identity = Identity {
            repository: "r".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        };
        let way = way_to_stop_short(&agent, &identity);
        assert!(way.starts_with(&agent.stop_short(&identity)), "{way}");
        assert!(way.ends_with(ONE_WAY_TO_ASK), "{way}");
        assert_eq!(
            way,
            way_to_stop_short(
                &agent,
                &Identity {
                    start: 2,
                    ..identity
                }
            ),
            "the way at the stage's second start"
        );
    }

    #[test]
    fn what_is_no_part_is_left_as_written() {
        assert_eq!(
            render("{{other}} {{brief", fill(None)),
            Ok("{{other}} {{brief".into())
        );
        assert!(asks("x {{brief}}", PromptPart::Brief));
        assert!(!asks("x {{#words}}{{/words}}", PromptPart::Words));
    }
}
