//! A stage's prompt, filled before it is sent
//! (a-prompt-is-filled-whole-and-never-sent-with-a-blank). Every part it
//! asks for is filled, and `{{#words}}…{{/words}}` only when there are
//! words. The one way to stop short is always given, saying it is the
//! agent's one way to ask, with the roles a stop-short may name after
//! every part the stage's repetitions share
//! (each-prompt-gives-its-agent-the-one-way-to-stop-short). The parts are
//! flume's own prompt vocabulary, not fields of the kind format
//! (flume-defines-no-field-of-the-kind-format).

use flume_seams::limits::List;
use flume_seams::{Agent, AnsweringRole, ChartSession, GroupHeld, Identity, PromptPart};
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

/// The words a stage that proposes is given after its own text and before
/// the way to stop short: the origin each claim it proposes names, and
/// that flume then waits on the person's round on that origin and brings
/// a send back to this session with the person's notes
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
pub(crate) fn proposing_text(origin: &str) -> String {
    format!(
        "This stage proposes claims under the origin {origin}: name that origin on each claim you propose. Once you have proposed them and are done, flume waits on the person's round on {origin}, keeping this session; where the person sends your proposal back, flume brings the send back to this session with the person's notes, and you answer each note with a new version under the same origin."
    )
}

/// The words a talk is given at the same place where its place keeps an
/// origin: what a claim it proposes names, and that the talk, once its
/// caller finishes it, waits on the person's round while one still waits
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn talk_text(origin: &str) -> String {
    format!(
        "A claim that you propose names the origin {origin}. Where one still waits once this talk is finished, flume waits on the person's round on {origin}, keeping this session; where the person sends your proposal back, flume brings the send back to this session with the person's notes, and you answer each note with a new version under the same origin."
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

/// One rule of a launch, `<name>@<version>`, and its text as the
/// repository's command printed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RuleText {
    pub rule: String,
    pub text: String,
}

/// The rules that a launch named for its work, as an agent's prompt gives
/// them: each text byte for byte under a line that names its rule, and the
/// repository's own `command`, by which the agent reads one again
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
pub(crate) fn rules_text(command: &[String], rules: &[RuleText]) -> String {
    let mut text = format!(
        "The rules that this work must keep, each whole as this repository keeps it. You hold them from here on. To read one again later, run `{} <name>@<version>`.\n\n",
        command.join(" ")
    );
    for (at, RuleText { rule, text: whole }) in rules.iter().enumerate() {
        let ends = if whole.ends_with('\n') { "\n" } else { "\n\n" };
        text.push_str(&format!(
            "=== Rule {} of {}: {rule} ===\n\n{whole}{ends}",
            at + 1,
            rules.len()
        ));
    }
    text.push_str("=== End of the rules ===");
    text
}

/// Whether `template` asks for `part` bare.
pub(crate) fn asks(template: &str, part: PromptPart) -> bool {
    template.contains(&format!("{{{{{}}}}}", part.name()))
}

/// The template with every part filled by `fill`, or the first part it
/// asks for with nothing to fill it
/// (a-prompt-is-filled-whole-and-never-sent-with-a-blank). The place's
/// `rules`, as [`rules_text`] gives them, stand after the first brief, and
/// before the first word of a prompt that has none, so what differs between
/// a stage's repetitions still stands last
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
/// a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
pub(crate) fn render(
    template: &str,
    fill: impl Fn(PromptPart) -> Option<String>,
    mut rules: Option<&str>,
) -> Result<String, PromptPart> {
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

    let mut text = String::new();
    let mut rest = sectioned.as_str();
    while let Some(open) = rest.find("{{") {
        text.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            text.push_str(&rest[open..]);
            rest = "";
            break;
        };
        let name = &after[..close];
        match PromptPart::named(name) {
            Some(part) => {
                text.push_str(&fill(part).ok_or(part)?);
                if part == PromptPart::Brief {
                    if let Some(rules) = rules.take() {
                        text.push_str("\n\n");
                        text.push_str(rules);
                    }
                }
            }
            None => text.push_str(&rest[open..open + 2 + close + 2]),
        }
        rest = &after[close + 2..];
    }
    text.push_str(rest);
    Ok(match rules {
        Some(rules) => format!("{rules}\n\n{text}"),
        None => text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::Policy;

    /// piece-rules' "Each rule of the work stands whole after the brief".
    #[test]
    fn each_rules_text_stands_as_printed() {
        let rule = |rule: &str, text: &str| RuleText {
            rule: rule.into(),
            text: text.into(),
        };
        let command = ["rules".to_string(), "print".to_string()];
        let rules = [
            rule("b-rule@2", "# B\n\n  Keep `{{words}}`.\t\n"),
            rule("a-rule@1", "A line.\r\nThe last, \u{e9}"),
        ];
        assert_eq!(
            rules_text(&command, &rules),
            "The rules that this work must keep, each whole as this repository keeps it. You hold them from here on. To read one again later, run `rules print <name>@<version>`.\n\n\
             === Rule 1 of 2: b-rule@2 ===\n\n\
             # B\n\n  Keep `{{words}}`.\t\n\n\
             === Rule 2 of 2: a-rule@1 ===\n\n\
             A line.\r\nThe last, \u{e9}\n\n\
             === End of the rules ==="
        );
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
                work_rules: false,
                repository_rules: false,
                standing: None,
                without_goals: false,
                without_intent: false,
                repository_rules: false,
            },
        };
        let template = "Session {{session}} tests {{file}}.";
        assert_eq!(
            render(template, |part| session_part(part, Some(&session)), None),
            Ok("Session 3 tests personas/c.md.".into())
        );
        assert_eq!(
            render(template, |part| session_part(part, None), None),
            Err(PromptPart::Session)
        );
        assert_eq!(
            render(
                "{{file}}",
                |part| session_part(
                    part,
                    Some(&ChartSession {
                        file: None,
                        ..session.clone()
                    })
                ),
                None
            ),
            Err(PromptPart::File),
            "a session its stage's entries gave no file"
        );
        assert_eq!(PromptPart::named("session"), Some(PromptPart::Session));
        assert_eq!(PromptPart::named("file"), Some(PromptPart::File));
    }

    #[test]
    fn every_part_asked_for_is_filled() {
        assert_eq!(
            render("{{brief}} / {{needs}}", fill(None), None),
            Ok("the brief, whole / stop short so".into())
        );
    }

    #[test]
    fn a_words_section_renders_only_with_words() {
        let template = "a{{#words}} [{{words}}]{{/words}} b";
        assert_eq!(render(template, fill(None), None), Ok("a b".into()));
        assert_eq!(
            render(template, fill(Some("w")), None),
            Ok("a [w] b".into())
        );
    }

    #[test]
    fn a_part_with_nothing_to_fill_it_is_named() {
        assert_eq!(
            render("{{brief}} {{words}}", fill(None), None),
            Err(PromptPart::Words)
        );
        assert_eq!(
            render("{{change}}", fill(None), None),
            Err(PromptPart::Change)
        );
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
            render("Build it.\n\n{{group}}", fill, None),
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
            render("Read {{notes}} first.", fill, None),
            Ok("Read /f/notes/code.md first.".into())
        );
        assert_eq!(render("{{notes}}", |_| None, None), Err(PromptPart::Notes));
        assert_eq!(render("{{group}}", |_| None, None), Err(PromptPart::Group));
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
            render("{{other}} {{brief", fill(None), None),
            Ok("{{other}} {{brief".into())
        );
        assert!(asks("x {{brief}}", PromptPart::Brief));
        assert!(!asks("x {{#words}}{{/words}}", PromptPart::Words));
    }
}
