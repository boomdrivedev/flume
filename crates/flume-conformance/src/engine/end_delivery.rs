//! Each end delivered once to each recipient: the settle that reads a
//! stage's end, a stage lost, a submission's outcome records it on the
//! place and sends it as a notice into each recipient's session that asks
//! no question, recorded with to whom and when; a recipient asking, gone or
//! under the printed command leaves it pending; and a tidied place's
//! document stays while an end of it is pending, until it is delivered or
//! the place dropped, a launch of the same name going on beside it
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it). A
//! wait by place answers an end pending for its recipient and delivers it,
//! reads one already delivered, and otherwise follows the host's state
//! under its timeout, settling nothing while a caller keeps watch over the
//! host and every place before each reading while none does, whatever
//! terminal the host binds; the inbox collects every end pending for a
//! recipient, each delivered once. An end for a role's address the host's
//! configuration gives a standing agent goes into the one agent of its name
//! the terminal finds in the session of the entry's stream at each settle,
//! none, two or a stream the host does not declare leaving it pending, and
//! nothing of where the agent was is kept
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).

use super::caller_waits::{asks_in_east, construct_asks};
use super::carried_conversations::{talk, talking};
use super::role_waking::answerer_behind;
use super::selected::HANDOVER;
use super::settling::{clear_seams, deliver_fix, seams_asked, write_change};
use super::stage_runs::east_and_west;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answer, EndStatus, WaitFor, WaitingPlace, Waits};
use flume_fakes::{every_version_but, Plan};
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "end delivery: a stage's end is delivered as one notice to its recipient and recorded with to whom and when",
            cites: &["43", "46", "95", "7"],
            run: a_delivery_and_its_record,
        },
        Scenario {
            name: "end delivery: a delivery whose agent's last words begin with a line starting partial: is a delivery like any other, its notice to ops naming code delivered alone and status giving no partial field on its end",
            cites: &["43", "95"],
            run: a_delivery_whose_last_words_begin_partial,
        },
        Scenario {
            name: "end delivery: An idle agent's stage ends short with one notice: code quiet past its limit with nothing delivered ends short in flume's words, ops gets one notice naming the retry that clears it, no agent is ended, and that retry starts code afresh",
            cites: &["41", "43", "44", "49", "198"],
            run: an_idle_agents_stage_ends_short_with_one_notice,
        },
        Scenario {
            name: "end delivery: An agent unread past its limit is reported once: a fix's code agent whose state the terminal cannot read from its beginning, settled again and again for an hour with nothing delivered, gives ops, whose inbox reads it, one notice past its 30-minute working limit naming what flume cannot read, none short of it and no second at later settles, its stage neither stuck nor ended short and no agent ended",
            cites: &["31", "43", "44", "118"],
            run: an_agent_unread_past_its_limit_is_reported_once,
        },
        Scenario {
            name: "end delivery: An agent read before its limit is not reported unread: a fix's code agent unread for 20 minutes, then read waiting, settled again and again until 45 minutes from its beginning, gives ops no notice and its place no end",
            cites: &["31", "43", "44", "118"],
            run: an_agent_read_before_its_limit_is_not_reported_unread,
        },
        Scenario {
            name: "end delivery: An agent waiting on its own work past its limit is reported once: a fix's code agent that delivered its commits and waits on its own work, a background task it named, settled again and again for an hour, gives ops, whose inbox reads it, one notice past its 30-minute working limit naming the task, none short of it and no second at later settles, its stage neither ended nor stuck and no agent ended",
            cites: &["31", "43", "44", "118"],
            run: an_agent_waiting_on_its_own_work_past_its_limit_is_reported_once,
        },
        Scenario {
            name: "end delivery: Own work that ends before the limit is not reported: a fix's code agent that works 40 minutes, waits on its own work for 20 and is then read with none, settled again and again, gives ops no notice and its place no end, its limit counted from its wait",
            cites: &["31", "43", "44", "118"],
            run: own_work_that_ends_before_the_limit_is_not_reported,
        },
        Scenario {
            name: "end delivery: a place settled again sends no second notice",
            cites: &["43", "74", "46"],
            run: settled_twice,
        },
        Scenario {
            name: "end delivery: an agent killed with nothing delivered is a lost end, delivered once with what flume read",
            cites: &["43", "45", "S28"],
            run: an_agent_killed,
        },
        Scenario {
            name: "end delivery: a failure and a later landing are each an end delivered once, with the merge queue's words and the commit",
            cites: &["43", "133", "44"],
            run: a_landing_and_a_failure,
        },
        Scenario {
            name: "end delivery: no notice is sent into a recipient asking a question, read unknown or at work, and the first settle that reads it waiting delivers it, a recipient's session typed into only at its wait",
            cites: &["43", "95", "38"],
            run: a_recipient_asking,
        },
        Scenario {
            name: "end delivery: an end its recipient's pane is asking at leaves its place unread by the watch's settle, its merge queue, terminal and agent program asked nothing of it, the watch's next settle once the pane waits hands it over by notice, and the settle after it reads nothing of the place in the terminal",
            cites: &["43", "225"],
            run: an_end_handed_on_once_its_recipient_waits,
        },
        Scenario {
            name: "end delivery: a watch's settle over three pending places tells ops of every end by one notice and reads the store's delivery events from the start once, the next reads none after its last number, and one after a second command confirms an end reads only what that command committed and sends no notice again (43, 75, 225)",
            cites: &["43", "225", "75"],
            run: a_watch_reads_the_deliveries_once,
        },
        Scenario {
            name: "end delivery: a recipient no session holds leaves the end pending, and the settle goes on",
            cites: &["43", "95", "46"],
            run: a_recipient_gone,
        },
        Scenario {
            name: "end delivery: a recipient scripted away and back is delivered to once it is back",
            cites: &["43", "95"],
            run: a_recipient_away_and_back,
        },
        Scenario {
            name: "end delivery: under a terminal that cannot send, nothing is sent and status gives every end pending",
            cites: &["43", "38", "119"],
            run: under_the_printed_command,
        },
        Scenario {
            name: "end delivery: a place landing with its recipient away is tidied, its document kept pending until its recipient confirms its ends, then removed, the store keeping every delivery event, its position and its name (weir 106, 107)",
            cites: &["43", "62", "66", "67"],
            run: a_landing_with_its_recipient_away,
        },
        Scenario {
            name: "end delivery: a tidied place dropped while an end is pending for boomdrive is refused naming boomdrive and flume confirm, its document and pending ends staying (weir I9)",
            cites: &["43", "62", "52"],
            run: dropped_while_pending,
        },
        Scenario {
            name: "end delivery: a place launched again while a tidied document of its name stays is made, the document's ends pending as they were",
            cites: &["3", "43", "62"],
            run: launched_again,
        },
        Scenario {
            name: "end delivery: a place landing with its recipient away is tidied, and once the recipient collects by the inbox the next settle removes its document",
            cites: &["43", "62", "66"],
            run: collected_after_the_tidy,
        },
        Scenario {
            name: "end delivery: a place launched for ops and boomdrive, which no pane holds, lands, ops has its notices and confirms them, and status gives the tidied place pending for boomdrive",
            cites: &["62"],
            run: kept_for_a_reader,
        },
        Scenario {
            name: "end delivery: a landing of a fix launched for ops and boomdrive, which no pane holds, is one notice to ops and none to boomdrive, its document kept with code's end and the landing pending for ops, handed to it by notice, and for boomdrive, handed to none, until ops confirms them and boomdrive's inbox naming the place confirms them",
            cites: &["43", "62"],
            run: a_landing_for_a_reader,
        },
        Scenario {
            name: "end delivery: a drop of a fix launched for east/planner, which acme declares with a run, and boomdrive records over/dropped pending for boomdrive alone, no notice sent and no run woken, its document kept until boomdrive's inbox collects it",
            cites: &["43", "52", "62"],
            run: a_drop_for_a_role_and_a_reader,
        },
        Scenario {
            name: "end delivery: a drop of a fix launched for east/planner alone records over/dropped pending for no one, sends no notice, wakes no run, and its tidy keeps no document",
            cites: &["43", "52", "62", "132"],
            run: a_drop_for_a_role_alone,
        },
        Scenario {
            name: "end delivery: a drop of a fix launched for ops, waiting in its pane, sends ops no notice, its over/dropped pending for ops and its document kept until ops's inbox collects it",
            cites: &["43", "52", "62"],
            run: a_drop_for_a_session_in_a_pane,
        },
        Scenario {
            name: "end delivery: a done of a place whose kind does not land, launched for boomdrive, records over/done pending for boomdrive, its document kept until collected",
            cites: &["43", "114"],
            run: a_done,
        },
        Scenario {
            name: "end delivery: a recipient restarted while waiting on a submission waits again and is answered at once with the landing, handed to it by the wait and still pending for it",
            cites: &["43", "77", "133"],
            run: a_restarted_recipient_waits_again,
        },
        Scenario {
            name: "end delivery: a wait run again with --confirm answers with the landing, its hand-over and the recipient's confirmation recorded together (weir 103)",
            cites: &["43", "133"],
            run: a_wait_that_confirms,
        },
        Scenario {
            name: "end delivery: a wait that finds nothing pending until its timeout exits still waiting and records nothing delivered",
            cites: &["43"],
            run: the_timeout,
        },
        Scenario {
            name: "end delivery: an end its recipient confirmed is answered to a wait as a read, handing nothing over again",
            cites: &["43", "74"],
            run: a_wait_reads_an_end_delivered,
        },
        Scenario {
            name: "end delivery: while a caller keeps watch a wait calls no seam but the store, and the place moves on only by the caller's settles",
            cites: &["43", "119", "120", "208"],
            run: a_wait_under_a_watch,
        },
        Scenario {
            name: "end delivery: while no caller keeps watch, under any terminal, a wait settles the places where something is pending before each reading",
            cites: &["43", "119", "122", "208", "225"],
            run: a_wait_attended,
        },
        Scenario {
            name: "end delivery: a wait on what the place has no end of and never will is refused naming why",
            cites: &["43", "2"],
            run: a_wait_refused,
        },
        Scenario {
            name: "end delivery: a restarted recipient collects by the inbox every end pending for it, each handed to it by the inbox and still pending, a second inbox giving them again, and status or another's inbox marks nothing",
            cites: &["43", "57"],
            run: collected_after_a_restart,
        },
        Scenario {
            name: "end delivery: an inbox with --confirm gives every end owed to its recipient, moving its position to the later one's number, and the next inbox gives nothing",
            cites: &["43", "57"],
            run: collected_and_confirmed,
        },
        Scenario {
            name: "end delivery: of two fixes launched for ops and boomdrive, which no pane holds, landed and tidied, the first's ends recorded before the second's, boomdrive's inbox with --confirm naming the first collects its ends alone and moves boomdrive's position to its landing's number, the second's ends and document staying until an inbox names it by its document",
            cites: &["43", "62"],
            run: an_inbox_naming_a_place,
        },
        Scenario {
            name: "end delivery: boomdrive's inbox with --confirm naming fix A, A's code end, then fix B's, then A's landing owed to it, gives A's code end and landing, moves its position to A's code end alone, names A's landing left owed, and B's code end stays owed",
            cites: &["43"],
            run: a_named_places_end_after_another_places,
        },
        Scenario {
            name: "end delivery: an inbox with --confirm naming no place, a message owed to east/planner in the store of the host past its position there, and an end owed to it in the store of local after a delivery to another, gives both, names none left owed, and moves its position in the store of the host to the message's number and its position in the store of local to the end's number",
            cites: &["43"],
            run: every_owed_delivery_given,
        },
        Scenario {
            name: "end delivery: a wait with --confirm on fix B's submission while fix A's code end is owed to ops and not given answers with B's landing, ops's position staying none and the landing named left owed",
            cites: &["43"],
            run: a_wait_behind_an_owed_end,
        },
        Scenario {
            name: "end delivery: an inbox naming a place under which no document stands is refused naming it, and marks nothing delivered",
            cites: &["43"],
            run: a_name_under_which_nothing_stands,
        },
        Scenario {
            name: "end delivery: a question collected by the inbox, then a restart: the next inbox collects nothing and gives the place waiting on a retry of construct, since the stop-short, with its words and key",
            cites: &["43", "130", "S94"],
            run: a_question_collected_then_a_restart,
        },
        Scenario {
            name: "end delivery: the inbox of the role a stop-short named gives the place waiting on it, naming the role as the stop-short's addressee",
            cites: &["43", "41", "193"],
            run: the_inbox_of_the_role_asked,
        },
        Scenario {
            name: "end delivery: the inbox of the answerer a stall was given to gives the place waiting, though the answerer is not among its recipients",
            cites: &["43", "130", "193"],
            run: the_answerers_waiting_places,
        },
        Scenario {
            name: "end delivery: a stop-short's notice is one line naming ops, the place, its brief's first line cut at 60 characters, construct needing an answer, and flume inbox as ops, its key and its confirm in what the inbox gives",
            cites: &["43", "S94", "95"],
            run: a_stop_shorts_notice,
        },
        Scenario {
            name: "end delivery: a delivery's notice is one line naming ops, the place, its brief cut, construct delivered, and flume inbox as ops",
            cites: &["43", "95"],
            run: a_deliverys_notice,
        },
        Scenario {
            name: "end delivery: a session's own inbox collects as the session the terminal names, never as the address its environment names, and gives none where no terminal names one",
            cites: &["43", "7", "190"],
            run: a_sessions_own_inbox,
        },
        Scenario {
            name: "end delivery: a restarted session's words give the place, the question, its key, its agent kept open and the three ways on, and nothing where nothing waits",
            cites: &["43", "130", "198", "S94"],
            run: a_restarted_sessions_words,
        },
        Scenario {
            name: "end delivery: two inboxes at once that confirm on receipt each give the ends they read, recording each hand-over in the store, and once both have committed nothing stays owed to ops and a third inbox gives nothing",
            cites: &["43", "75"],
            run: two_inboxes_at_once,
        },
        Scenario {
            name: "end delivery: an end for a standing address goes as one notice into the agent of the entry's name waiting in the entry's session, recorded delivered to the address, and no place is made",
            cites: &["43", "132"],
            run: a_standing_agent_waiting,
        },
        Scenario {
            name: "end delivery: a notice into a standing agent names the inbox of the address it was owed under, which the agent's own name in its pane is not: a confirm as that address delivers the end, and a confirm as the pane's name is refused",
            cites: &["43", "132"],
            run: a_notice_names_its_recipient,
        },
        Scenario {
            name: "end delivery: no notice goes into a standing agent asking, and the first settle that reads it waiting delivers the end once",
            cites: &["43", "95"],
            run: a_standing_agent_asking,
        },
        Scenario {
            name: "end delivery: A send to a standing agent with no answer: a notice typed into a standing agent whose terminal gives no answer is handed over once with no claim left, the next settle typing nothing and the one after ten minutes unread typing the line again with no second hand-over",
            cites: &["43", "54", "132"],
            run: a_send_to_a_standing_agent_with_no_answer,
        },
        Scenario {
            name: "end delivery: no agent of the standing entry's name in its session leaves the end pending, nothing claimed, and the settle goes on",
            cites: &["132", "43"],
            run: no_agent_of_the_name,
        },
        Scenario {
            name: "end delivery: two agents of the standing entry's name in its session each take no notice, and the end stays pending",
            cites: &["132"],
            run: two_agents_of_the_name,
        },
        Scenario {
            name: "end delivery: a standing agent removed and another added under its name takes the next notice, and the removed one no second",
            cites: &["132"],
            run: an_agent_revived_under_its_name,
        },
        Scenario {
            name: "end delivery: a standing entry naming no session is sought in the session its address's stream names, in that stream's terminal",
            cites: &["143", "190", "132", "193"],
            run: the_session_from_the_addresss_stream,
        },
        Scenario {
            name: "end delivery: a standing entry of an address of the default stream naming no session is sought in the terminal's own part where the default stream names no session",
            cites: &["107", "143", "132", "193"],
            run: the_default_streams_own_session,
        },
        Scenario {
            name: "end delivery: a standing entry whose address names a stream the host does not declare asks no terminal, and the end stays pending",
            cites: &["143", "132", "193"],
            run: a_stream_not_declared,
        },
        Scenario {
            name: "end delivery: the inbox collects an end pending for a standing address whose agent is away, handed to the address by the inbox and pending for it, and no later settle sends a notice of it",
            cites: &["43", "132"],
            run: the_inbox_collects_for_a_standing_address,
        },
        Scenario {
            name: "end delivery: a talk read lost while the agent the terminal brought back bare stands in its pane ends with left_in_pane, its one notice to ops saying flume left the agent in its pane",
            cites: &["S113", "43", "77"],
            run: a_lost_talk_with_a_bare_agent,
        },
        Scenario {
            name: "end delivery: a talk whose agent was killed ends with no agent left, its notice saying nothing of one",
            cites: &["43", "45"],
            run: a_lost_talk_with_no_agent,
        },
        Scenario {
            name: "end delivery: a code end handed to ops by notice, ops cleared before it confirms it, stays pending for ops, no second notice going at later settles, and ops's next inbox gives it (S122)",
            cites: &["43", "74"],
            run: handed_and_stopped_before_acting,
        },
        Scenario {
            name: "end delivery: a notice answered sent whose hand-over the store of its drive refused is sent no second time, and the next settle records its hand-over at the claim's time",
            cites: &["43", "75"],
            run: a_notice_claimed_and_not_recorded,
        },
        Scenario {
            name: "end delivery: a notice answered sent whose claim another settle records before the sender's own record is recorded handed over to ops once, at the claim's time",
            cites: &["43", "75"],
            run: a_notice_recorded_by_two_settles,
        },
        Scenario {
            name: "end delivery: a notice whose send is refused while another settle reads its claim has its claim taken back, the hand-over recorded by neither, and the settle's later delivery sends it to ops once",
            cites: &["43", "75"],
            run: a_notice_refused_while_another_settle_reads_its_claim,
        },
        Scenario {
            name: "end delivery: an inbox that hands ops a code end between a settle's reading and its claim of the notice is followed by no notice, the claim taken back",
            cites: &["43", "75"],
            run: an_inbox_before_the_notices_claim,
        },
        Scenario {
            name: "end delivery: ops confirming a code end's delivery key twice moves its position to the end's number with when, the end delivered to ops, and the second writes nothing and gives the position unmoved and when it moved there (weir 102)",
            cites: &["43", "74"],
            run: confirmed_twice,
        },
        Scenario {
            name: "end delivery: ops confirming the later of two owed ends' keys delivers both, its position at the later's number",
            cites: &["43"],
            run: a_later_key_delivers_the_earlier,
        },
        Scenario {
            name: "end delivery: the host naming runner a reader with storage of its own, a fix for ops and runner delivers its code end while both wait in their panes, one notice going to ops and none to runner, the end's delivery naming both and no hand-over to runner recorded",
            cites: &["43"],
            run: a_recipient_that_is_a_reader_with_storage,
        },
        Scenario {
            name: "end delivery: the host naming runner a reader with storage of its own, a fix for runner alone lands, no notice sent, the tidy keeping no document of the place and the store of the place's drive keeping the landing's delivery",
            cites: &["43"],
            run: a_reader_with_storage_alone,
        },
        Scenario {
            name: "end delivery: flume confirm as runner, a reader with storage of its own, of a key naming it is refused naming runner and --after, nothing written",
            cites: &["43"],
            run: a_confirm_by_a_reader_with_storage_refused,
        },
        Scenario {
            name: "end delivery: status of a place whose code end names ops and runner, runner a reader with storage of its own, past the host's span gives the end expired for ops and runner keeping its own position, which the host's expired does not list",
            cites: &["43"],
            run: status_of_an_end_for_a_reader_with_storage,
        },
        Scenario {
            name: "end delivery: runner, a reader with storage of its own, reading the store of local after 0 while it holds three deliveries naming it, then after the first read's last number once a delivery to another reader and an end for runner are recorded, is given the three with their numbers and a last number at or past the third's, then the end for runner alone with its number as the last number, the store holding no hand-over and no position of runner",
            cites: &["43"],
            run: read_twice,
        },
        Scenario {
            name: "end delivery: runner reading past an end whose place's documents were removed is given the end's key, number and message as its delivery recorded them",
            cites: &["43"],
            run: an_end_whose_place_is_gone,
        },
        Scenario {
            name: "end delivery: ops confirming a key of boomdrive's end is refused naming the key and reader, and a key no end is under refused naming key, nothing written (weir 102)",
            cites: &["43"],
            run: a_key_of_another_recipients,
        },
        Scenario {
            name: "end delivery: a fix for the misspelt bomdrive lands and nothing collects its ends; a week on, status gives each expired for bomdrive, a name never confirmed under, the host lists them, the tidied document stays and its drop is refused naming bomdrive (S123; weir 104, 106)",
            cites: &["43", "56", "62"],
            run: a_misspelt_recipient,
        },
        Scenario {
            name: "end delivery: the operator confirming as bomdrive the expired ends' delivery keys delivers them, bomdrive reads known, and the next settle removes the document (weir 104, 106, 107)",
            cites: &["43", "56", "62"],
            run: confirmed_once_expired,
        },
        Scenario {
            name: "end delivery: a fix launched, landed and tidied with nothing pending, then launched again, keys its two code ends' deliveries by two tokens, the second's recorded owed to its recipient (C.7; weir 101)",
            cites: &["43", "3"],
            run: a_place_launched_twice,
        },
        Scenario {
            name: "end delivery: a code end delivered while the store of its drive speaks every version but 4 is given by status pending for ops with no delivery key and no expiry, the store taking no delivery's event, and once the store speaks version 4 and the place's next write commits its delivery status names its key and ops's confirmation of that key is taken (43, 56; weir 101, 102)",
            cites: &["43", "56"],
            run: a_delivery_not_yet_recorded,
        },
        Scenario {
            name: "end delivery: a fix for ops and boomdrive lands, both confirm its code end and ops its landing; its tidied document stays owed to boomdrive and keeps both deliveries through every settle and every command that settles the host, status naming each key, code's delivered to both and the landing owed to boomdrive, no second notice going to ops, and only once boomdrive's position passes the landing does a settle remove the document, the store keeping both deliveries (43, 62; weir 107, I9)",
            cites: &["43", "62"],
            run: a_tidied_place_keeps_its_deliveries,
        },
        Scenario {
            name: "end delivery: the host naming runner a reader with storage of its own, a fix for ops and runner lands and ops confirms its landing; once settled and tidied the place's documents are removed, both deliveries stay in the store of the place's drive, and a read by runner after 0 gives both",
            cites: &["43", "62"],
            run: a_delivery_that_names_a_reader_with_storage,
        },
        Scenario {
            name: "end delivery: flume's log names each delivery a commit records once its store numbers it, its key, its drive, its number, its place, its readers and its expiry, once however often the place is settled (43, 62; weir 101, 107)",
            cites: &["43", "62"],
            run: the_log_names_each_delivery,
        },
        Scenario {
            name: "end delivery: a fix for ops lands while ops is away and the store refuses that it is tidied: the place stands with its work gone, status giving its ends pending for ops with their keys and flume's log saying why, and the next settle tidies it and keeps it for them (43, 62; weir I9)",
            cites: &["43", "62"],
            run: a_tidy_not_written,
        },
    ]
}

/// A fix named `name` launched for the recipient `ops` and begun.
pub(super) fn fix_for_ops(world: &World, name: &str) -> Result<PlaceId, String> {
    let mut launch = launch("fix", name, Some("mend it"));
    launch.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&launch))?;
    let id = World::id("fix", name);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    Ok(id)
}

/// The place's ends as status gives them.
fn ends(world: &World, id: &PlaceId) -> Result<Vec<EndStatus>, String> {
    Ok(world.status(id)?.ends)
}

/// The notice a fix `name`'s end is sent as: its brief, what ended, its key
/// and the command that reads it, `flume inbox` where the place waits on
/// its caller's move and `flume status` otherwise.
fn notice(name: &str, what: &str, key: &str, read: &str) -> String {
    format!("flume: fix--{name} (mend it) {what} [{key}]; read: {read}")
}

/// The notice of a fix `name`'s code delivered at its first start, which
/// waits on no move of its caller's.
fn delivered(name: &str) -> String {
    notice(
        name,
        "code delivered",
        "stage/code/1/delivered",
        &format!("flume status fix--{name}"),
    )
}

/// The tidied documents standing on the host.
pub(crate) fn tidied(world: &World) -> Vec<HeldState> {
    world
        .store
        .every_versioned()
        .into_iter()
        .map(|read| read.state)
        .filter(|held| matches!(held.phase, Phase::Tidied { .. }))
        .collect()
}

fn a_delivery_and_its_record(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(&delivered("one"), "ops")],
        "the notices to ops"
    );
    let ends = ends(&world, &id)?;
    let end = ends.first().ok_or("no end recorded")?;
    ensure!(
        matches!(&end.end.of, EndOf::Stage { stage, state: StageState::Delivered, end, .. }
            if stage == "code" && end.head.is_some()),
        "the end: {:?}",
        end.end.of
    );
    ensure_eq!(
        end.deliveries
            .iter()
            .map(|delivery| (delivery.recipient.as_str(), delivery.at, delivery.by))
            .collect::<Vec<_>>(),
        vec![("ops", world.host.now(), DeliveredBy::Notice)],
        "the delivery recorded"
    );
    ensure_eq!(
        end.pending_for,
        vec!["ops".to_string()],
        "pending for, handed and not confirmed"
    );
    Ok(())
}

/// A delivery is all its place's name says, so flume reads no part of one
/// from its agent's words: a fix's code agent whose last words begin with
/// a line starting `partial:` delivers, the one notice to ops names `code
/// delivered` alone, and status gives no `partial` field, on the stage's
/// end or on the end recorded. The person, 2026-12-18, of a chore that
/// landed with a part left: "It seems unambiguous to me".
fn a_delivery_whose_last_words_begin_partial(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "part")?;
    world.agent.set_last_words(
        &World::identity("fix", "part", "code", 1),
        "partial: b.rs is left, since docs/b.md does not exist\n\nI made a.rs.",
    );
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(&delivered("part"), "ops")],
        "the notices to ops"
    );
    let status = world.status(&id)?;
    ensure!(
        matches!(status.ends.first().map(|end| &end.end.of),
            Some(EndOf::Stage { stage, state: StageState::Delivered, .. }) if stage == "code"),
        "the end recorded: {:?}",
        status.ends
    );
    let written = serde_json::to_string(&status).map_err(|error| error.to_string())?;
    ensure!(
        !written.contains("\"partial\"") && !written.contains("b.rs is left"),
        "status gives a part: {written}"
    );
    Ok(())
}

/// An idle agent's stage ends short with one notice, and the retry clears
/// it: a fix's code agent, with no way to send back, quiet past its
/// 30-minute limit with nothing delivered, is ended short by the settle
/// that reads it stuck, in flume's words naming it and the retry that
/// clears it; ops is sent that one end as one notice, however often the
/// place is settled; the agent is kept open, not ended, and the place waits
/// on that stop-short; and the retry the notice names ends the quiet agent
/// and starts code afresh
/// (a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
fn an_idle_agents_stage_ends_short_with_one_notice(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.agent.no_send_back();
    let id = fix_for_ops(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_last_words(&code, "I wait on nothing");
    world.settle(&id);
    let quiet_from = world.host.now();
    world.host.advance(29 * 60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code short of its limit"
    );
    ensure_eq!(
        world.terminal.notices("ops"),
        Vec::<String>::new(),
        "the notices to ops short of the limit"
    );
    world.host.advance(2 * 60);
    world.settle(&id);
    let ended_at = world.host.now();
    // Settled again and again within the place's five-minute stall bound,
    // past which it is stalled as after any stop-short.
    for _ in 0..3 {
        world.host.advance(60);
        world.settle(&id);
    }
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "agents ended");
    let status = world.status(&id)?;
    let end = status.stages[0].end.clone().ok_or("code has no end")?;
    let words = end.words.clone().unwrap_or_default();
    ensure!(
        words.contains(&code.to_string()) && words.contains("`flume retry fix--one`"),
        "the end's words name neither the agent nor the retry: {words}"
    );
    ensure_eq!(end.needs, Some(StopKind::NeedsAnswer), "what the end needs");
    ensure!(
        end.idle_since.is_some_and(|since| since <= quiet_from),
        "the end records no first quiet reading at or before {quiet_from}: {:?}",
        end.idle_since
    );
    ensure_eq!(
        end.last_words.as_deref(),
        Some("I wait on nothing"),
        "the agent's last words"
    );
    let until = ended_at + 3600;
    ensure_eq!(end.open_until, Some(until), "kept open until");
    let message = format!(
        "flume: fix--one (mend it) code idle, ended short by flume, its agent kept open for the answer until {until} [stage/code/1/ended-short]; clear: flume retry fix--one; read: flume inbox"
    );
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(&message, "ops")],
        "the one notice to ops"
    );
    ensure_eq!(
        ends(&world, &id)?.len(),
        1,
        "the place's ends: the end short alone, no stuck end beside it"
    );
    ensure!(
        world
            .held(&id)
            .and_then(|held| held.waiting)
            .is_some_and(|waiting| {
                waiting.on.why == Waits::Answer && waiting.on.stage.as_deref() == Some("code")
            }),
        "the place does not wait on code's answer: {:?}",
        world.held(&id).and_then(|held| held.waiting)
    );
    let retried = world
        .engine
        .retry(&id, flume_core::Retry::Current, None, false);
    ensure!(
        retried.refusal().is_none(),
        "the retry was refused: {retried:?}"
    );
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("close"), 1, "agents ended");
    ensure_eq!(
        world.held(&id).and_then(|held| held.stages[0]
            .start
            .as_ref()
            .map(|start| (start.n, !start.exited()))),
        Some((2, true)),
        "code's start after the retry"
    );
    Ok(())
}

/// An agent flume cannot read past its stage's working limit is reported
/// once to the place's recipients, as one working past it is, and is not
/// quiet, so its stage is never read stuck and its agent never ended
/// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
/// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
fn an_agent_unread_past_its_limit_is_reported_once(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.agent.no_send_back();
    let id = fix_for_ops(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Unknown);
    world.settle(&id);
    let unread_from = world.host.now();
    world.host.advance(29 * 60);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        Vec::<String>::new(),
        "the notices to ops short of the limit"
    );
    ensure_eq!(
        ends(&world, &id)?.len(),
        0,
        "the place's ends short of the limit"
    );
    world.host.advance(2 * 60);
    world.settle(&id);
    let message = notice(
        "one",
        "code agent unread past its limit: flume cannot read the agent's state, so it neither reads it stuck nor ends it",
        "unread/code/1",
        "flume status fix--one",
    );
    let once = vec![world.told_of(&message, "ops")];
    ensure_eq!(world.terminal.notices("ops"), once, "the one notice to ops");
    world.reads("ops");
    // Settled again and again for the rest of the hour, the agent unread
    // throughout.
    for _ in 0..6 {
        world.host.advance(5 * 60);
        world.settle(&id);
    }
    ensure_eq!(
        world.terminal.notices("ops"),
        once,
        "the notices to ops an hour on"
    );
    let ends = ends(&world, &id)?;
    ensure_eq!(
        ends.iter()
            .map(|end| end.end.of.clone())
            .collect::<Vec<_>>(),
        vec![EndOf::Unread {
            stage: "code".into(),
            start: 1,
            since: unread_from,
            unread: vec!["the agent's state".into()],
        }],
        "the place's ends an hour on"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code an hour on"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "agents ended");
    Ok(())
}

/// A reading that clears an unread agent before its stage's working limit
/// leaves nothing to report.
fn an_agent_read_before_its_limit_is_not_reported_unread(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.agent.no_send_back();
    let id = fix_for_ops(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Unknown);
    world.settle(&id);
    for _ in 0..2 {
        world.host.advance(10 * 60);
        world.settle(&id);
    }
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    for _ in 0..5 {
        world.host.advance(5 * 60);
        world.settle(&id);
    }
    ensure_eq!(
        world.terminal.notices("ops"),
        Vec::<String>::new(),
        "the notices to ops 45 minutes on"
    );
    ensure_eq!(
        ends(&world, &id)?.len(),
        0,
        "the place's ends 45 minutes on"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, quiet 25 minutes under its 30-minute limit"
    );
    Ok(())
}

/// An agent that waits on its own work past its stage's working limit,
/// counted from the wait, is reported once to the place's recipients,
/// naming each task of it, and is not quiet, so its stage is never ended
/// and its agent never ended
/// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said,
/// a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
/// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
fn an_agent_waiting_on_its_own_work_past_its_limit_is_reported_once(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.agent.no_send_back();
    let id = fix_for_ops(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    let task = OwnTask {
        id: "b1".into(),
        description: Some("run the suite".into()),
        since: Some(world.host.now()),
    };
    world.agent.set_own_work(&code, Reading::Yes);
    world.agent.set_own_tasks(&code, vec![task.clone()]);
    deliver_fix(&world, &id);
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    let waiting_from = world.host.now();
    world.host.advance(29 * 60);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        Vec::<String>::new(),
        "the notices to ops short of the limit"
    );
    ensure_eq!(
        ends(&world, &id)?.len(),
        0,
        "the place's ends short of the limit"
    );
    world.host.advance(2 * 60);
    world.settle(&id);
    let message = notice(
        "one",
        "code agent waiting on its own work past its limit: the task b1, so flume neither reads it quiet nor ends it",
        "own-work/code/1",
        "flume status fix--one",
    );
    let once = vec![world.told_of(&message, "ops")];
    ensure_eq!(world.terminal.notices("ops"), once, "the one notice to ops");
    world.reads("ops");
    // Settled again and again for the rest of the hour, its own work
    // running throughout.
    for _ in 0..6 {
        world.host.advance(5 * 60);
        world.settle(&id);
    }
    ensure_eq!(
        world.terminal.notices("ops"),
        once,
        "the notices to ops an hour on"
    );
    ensure_eq!(
        ends(&world, &id)?
            .iter()
            .map(|end| end.end.of.clone())
            .collect::<Vec<_>>(),
        vec![EndOf::OwnWork {
            stage: "code".into(),
            start: 1,
            since: waiting_from,
            tasks: vec![OwnTask {
                description: None,
                ..task
            }],
        }],
        "the place's ends an hour on"
    );
    // What the agent said that its task is stays on its computer, in the
    // start's folder.
    let folder = world.store.folder(&id);
    let start = World::identity("fix", "one", "code", 1);
    let kept = world
        .store
        .read_file(&id, &format!("{folder}/ran/{start}/own-tasks.json"));
    ensure!(
        kept.as_deref()
            .is_some_and(|kept| kept.contains("run the suite")),
        "what the start's folder keeps: {kept:?}"
    );
    for event in world.drive.events() {
        let args = event.args().to_string();
        ensure!(!args.contains("run the suite"), "{}: {args}", event.name());
    }
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code an hour on"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "agents ended");
    Ok(())
}

/// The working limit of an agent waiting on its own work counts from the
/// wait: an agent that worked past the limit and then waits on its own
/// work for less than it, and is then read with none, is not reported.
fn own_work_that_ends_before_the_limit_is_not_reported(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.agent.no_send_back();
    let id = fix_for_ops(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    for _ in 0..4 {
        world.host.advance(10 * 60);
        world.settle(&id);
    }
    world.agent.set_own_work(&code, Reading::Yes);
    world.agent.set_own_tasks(
        &code,
        vec![OwnTask {
            id: "b1".into(),
            description: Some("run the suite".into()),
            since: Some(world.host.now()),
        }],
    );
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    for _ in 0..4 {
        world.host.advance(5 * 60);
        world.settle(&id);
    }
    world.agent.set_own_work(&code, Reading::No);
    world.agent.set_own_tasks(&code, vec![]);
    for _ in 0..2 {
        world.host.advance(5 * 60);
        world.settle(&id);
    }
    ensure_eq!(
        world.terminal.notices("ops"),
        Vec::<String>::new(),
        "the notices to ops 70 minutes on"
    );
    ensure_eq!(
        ends(&world, &id)?.len(),
        0,
        "the place's ends 70 minutes on"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, quiet 10 minutes under its 30-minute limit"
    );
    Ok(())
}

fn settled_twice(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    world.settle(&id);
    world.engine().settle(None);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices to ops");
    ensure_eq!(ends(&world, &id)?.len(), 1, "ends recorded");
    Ok(())
}

fn an_agent_killed(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = fix_for_ops(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_last_words(&code, "I was cut off");
    world.terminal.kill(&code);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(
            &notice("one", "code lost", "stage/code/1/lost", "flume inbox"),
            "ops"
        )],
        "the notices to ops"
    );
    let ends = ends(&world, &id)?;
    ensure_eq!(ends.len(), 1, "ends recorded");
    ensure!(
        matches!(&ends[0].end.of, EndOf::Stage { state: StageState::Lost, end, .. }
            if end.last_words.as_deref() == Some("I was cut off")),
        "the lost end carries no reading: {:?}",
        ends[0].end.of
    );
    Ok(())
}

fn a_landing_and_a_failure(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .queue
        .plan_submits(vec![Plan::Fail("test x failed".into()), Plan::Land]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    let failed = ends(&world, &id)?
        .into_iter()
        .find(|end| matches!(end.end.of, EndOf::Submission { .. }))
        .ok_or("no submission end")?;
    ensure!(
        matches!(&failed.end.of, EndOf::Submission { submit: 1, verdict: Verdict::Failed { words }, .. }
            if words.contains("test x failed")),
        "the failure: {:?}",
        failed.end.of
    );
    ensure_eq!(
        world.stage_state(&id, "code").map(StageState::running),
        Some(true),
        "code running again"
    );
    world.reads("ops");
    world.settle(&id);
    deliver_fix(&world, &id);
    let second = world.git.branch_head(REPOSITORY, "fix/one");
    let second = second.ok_or("no fix/one")?;
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place stands");
    let landed = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    for what in [
        "code delivered".to_string(),
        "submission failed".to_string(),
        format!("submission landed {landed}, sent at {second}"),
    ] {
        let sent = world.noticed("ops", &format!("flume: fix--one (mend it) {what} ["));
        let once = if what == "code delivered" { 2 } else { 1 };
        ensure_eq!(sent, once, "notices of {what}");
    }
    ensure_eq!(tidied(&world).len(), 1, "documents kept pending for ops");
    world.confirm_every("ops");
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "a document kept with nothing pending"
    );
    Ok(())
}

fn a_recipient_asking(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a question"
    );
    ensure_eq!(
        ends(&world, &id)?
            .first()
            .map(|end| end.pending_for.clone()),
        Some(vec!["ops".to_string()]),
        "pending"
    );
    world.terminal.set_session_state("ops", AgentState::Unknown);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a session read unknown"
    );
    world.terminal.set_session_state("ops", AgentState::Working);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice typed into a session at work"
    );
    world.terminal.set_session_state("ops", AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(&delivered("one"), "ops")],
        "the notices once ops asks nothing"
    );
    Ok(())
}

/// An end handed on once its recipient waits: a fix's code stage delivers
/// while its recipient's pane asks a question, so no notice is sent, its
/// submission held; the watch's settle while the pane asks names nothing of
/// the fix in the fake merge queue's, terminal's or agent program's log,
/// handing the end over being the host's own step; the pane then waits, the
/// watch's next settle hands the end to the recipient by notice, and the
/// settle after it names nothing of the fix either
/// (a-settle-reads-only-the-places-where-something-is-pending).
fn an_end_handed_on_once_its_recipient_waits(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.recipients = vec!["ops".into()];
    // A fix of a kind that does not land waits on its caller once code
    // delivered, so its end alone is pending.
    let code = stage("code", Some(Deliverable::Commits), "{{brief}}");
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("fix", false, vec![code])]);
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "code"
    );
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a question"
    );
    clear_seams(&world);
    world.engine.settle_every(60);
    let asked = seams_asked(&world);
    ensure!(
        !asked
            .iter()
            .any(|call| call.contains("fix--one") || call.contains("fix/one")),
        "the watch's settle while ops asks read the fix: {asked:?}"
    );
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a question at the watch's settle"
    );
    world.terminal.set_session_state("ops", AgentState::Waiting);
    world.engine.settle_every(60);
    let notices = world.terminal.notices("ops");
    ensure!(
        notices.len() == 1 && notices[0].contains("code delivered"),
        "the notices at the watch's next settle: {notices:?}"
    );
    world.terminal.log.clear();
    world.engine.settle_every(60);
    let asked = world.terminal.log.calls();
    ensure!(
        !asked
            .iter()
            .any(|call| call.contains("fix--one") || call.contains("fix/one")),
        "the settle after the hand-over asked the terminal of the fix: {asked:?}"
    );
    ensure_eq!(
        world.terminal.notices("ops").len(),
        1,
        "the notices after the next settle"
    );
    Ok(())
}

/// The reads of the store of `local`'s delivery events since its log was
/// last cleared, each `deliveries <after>`.
fn deliveries_read(world: &World) -> Vec<String> {
    world.drive.log.of("deliveries")
}

/// The number of the last delivery event the store of `local` holds.
fn last_number(world: &World) -> u64 {
    world
        .drive
        .delivery_events(0)
        .ok()
        .and_then(|given| given.events.last().map(|numbered| numbered.number.get()))
        .unwrap_or(0)
}

/// deliveries' "A watch's settle over three pending places": three fixes
/// for `ops` delivered while its pane asks; once the pane waits, a watch's
/// settle hands every end to `ops`, reading the store's delivery events
/// from the start once; a second settle with nothing committed since reads
/// none after its last number; and a third, after a second command
/// confirms one of the ends, reads only what that command committed after
/// it, and sends no notice again
/// (a-reader-keeps-its-own-position; 43, 75, 225).
fn a_watch_reads_the_deliveries_once(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    let names = ["one", "two", "three"];
    for name in names {
        let mut fix = launch("fix", name, Some("mend it"));
        fix.recipients = vec!["ops".into()];
        world.queue.plan_submits(vec![Plan::Hold]);
        launched(&world.engine().launch(&fix))?;
        let id = World::id("fix", name);
        world.settle(&id);
        deliver_fix(&world, &id);
        world.settle(&id);
    }
    world.terminal.set_session_state("ops", AgentState::Waiting);
    let watch = world.engine();
    world.drive.log.clear();
    watch.settle_every(60);
    let notices = world.terminal.notices("ops");
    ensure!(
        notices.len() == 1
            && names
                .iter()
                .all(|name| world.noticed("ops", &format!("fix--{name} ")) == 1),
        "the notices at the watch's settle: {notices:?}"
    );
    let reads = deliveries_read(&world);
    ensure_eq!(
        reads.iter().filter(|read| *read == "deliveries 0").count(),
        1,
        "the reads from the start by the watch's first settle: {reads:?}"
    );
    let last = last_number(&world);
    world.drive.log.clear();
    watch.settle_every(60);
    let after = format!("deliveries {last}");
    let reads = deliveries_read(&world);
    ensure!(
        !reads.is_empty() && reads.iter().all(|read| *read == after),
        "the reads by a settle after nothing was committed: {reads:?}"
    );
    let key = world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery of fix--one's end")?;
    ensure!(
        matches!(
            world.engine().confirm("ops", std::slice::from_ref(&key)),
            Answer::Confirmed { .. }
        ),
        "ops confirmed {key}"
    );
    world.drive.log.clear();
    watch.settle_every(60);
    let reads = deliveries_read(&world);
    ensure!(
        reads.first() == Some(&after) && !reads.iter().any(|read| read == "deliveries 0"),
        "the reads once another command confirmed: {reads:?}"
    );
    ensure_eq!(
        world.terminal.notices("ops"),
        notices,
        "the notices after the confirmation"
    );
    Ok(())
}

fn a_recipient_gone(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent to nobody"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "the place submitted");
    ensure_eq!(
        ends(&world, &id)?
            .first()
            .map(|end| end.pending_for.clone()),
        Some(vec!["ops".to_string()]),
        "pending"
    );
    Ok(())
}

fn a_recipient_away_and_back(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    world.terminal.remove_session("ops");
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice to ops while away"
    );
    world.terminal.add_session("ops", AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(&delivered("one"), "ops")],
        "the notices once ops is back"
    );
    Ok(())
}

fn under_the_printed_command(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.cannot_send();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    world.settle(&id);
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent: {:?}",
        world.terminal.every_notice()
    );
    let ends = ends(&world, &id)?;
    ensure!(!ends.is_empty(), "no end recorded");
    for end in &ends {
        ensure_eq!(end.pending_for, vec!["ops".to_string()], "pending");
        ensure!(end.deliveries.is_empty(), "a delivery recorded");
    }
    Ok(())
}

/// A fix for `ops` landed while no session is named `ops`, tidied.
fn landed_away(world: &World, name: &str) -> Result<PlaceId, String> {
    let id = fix_for_ops(world, name)?;
    deliver_fix(world, &id);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place's own document");
    ensure!(!world.place.exists(&id.0), "the landed place's worktree");
    Ok(id)
}

fn a_landing_with_its_recipient_away(_: &()) -> Outcome {
    let world = World::new();
    let id = landed_away(&world, "one")?;
    ensure!(
        world.git.branch_head(REPOSITORY, "fix/one").is_none(),
        "the landed place's branch"
    );
    let kept = tidied(&world);
    ensure_eq!(kept.len(), 1, "tidied documents");
    let kept_id = kept[0].place.id.clone();
    let status = world.status(&id)?;
    ensure!(
        matches!(&status.phase, Phase::Tidied { pending_for, .. } if pending_for == &vec!["ops".to_string()]),
        "the tidied place's phase: {:?}",
        status.phase
    );
    ensure!(
        status
            .ends
            .iter()
            .all(|end| end.pending_for == vec!["ops".to_string()]),
        "ends: {:?}",
        status.ends
    );
    world.terminal.add_session("ops", AgentState::Waiting);
    world.engine().settle(None);
    ensure_eq!(
        (
            world.terminal.notices("ops").len(),
            world.noticed("ops", "fix--one")
        ),
        (1, 2),
        "the notices once ops is back, its two ends in one"
    );
    ensure!(
        world.held(&kept_id).is_some(),
        "the document gone while its ends are handed and not confirmed"
    );
    world.confirm_every("ops");
    world.engine().settle(None);
    ensure!(
        world.held(&kept_id).is_none(),
        "the document kept once every end was delivered"
    );
    // The store's log keeps every delivery event: both ends' deliveries,
    // their hand-overs, ops's confirm and its name known
    // (a-prune-keeps-each-readers-position-and-the-logs-last-number).
    let formats: Vec<&str> = world
        .deliveries()
        .iter()
        .map(weir_delivery::Event::format)
        .collect();
    ensure!(
        formats
            .iter()
            .filter(|format| **format == weir_delivery::DELIVERY)
            .count()
            == 2
            && formats.contains(&weir_delivery::CONFIRMATION)
            && formats.contains(&weir_delivery::KNOWN),
        "the delivery events kept once the document went: {formats:?}"
    );
    let owing = world.owing();
    ensure!(
        owing.position(LOCAL_DRIVE, "ops").is_some() && owing.known.contains("ops"),
        "ops's position and its name: {owing:?}"
    );
    Ok(())
}

/// A tidied place dropped while an end is pending for `boomdrive` is
/// refused naming `boomdrive` and `flume confirm`, and its document and
/// pending ends stay (flume-keeps-only-the-live-state-of-its-places).
fn dropped_while_pending(_: &()) -> Outcome {
    let world = World::new();
    let id = landed_with(&world, "one", &["boomdrive"])?;
    let before = tidied(&world);
    ensure_eq!(before.len(), 1, "tidied documents");
    let answer = world.engine().drop_place(&id, false);
    let reason = refused(&answer)?;
    ensure!(
        reason.contains("boomdrive") && reason.contains("flume confirm"),
        "the drop's refusal: {reason}"
    );
    ensure_eq!(
        tidied(&world),
        before,
        "the document after the refused drop"
    );
    ensure!(
        world
            .status(&id)?
            .ends
            .iter()
            .all(|end| end.pending_for == vec!["boomdrive".to_string()]),
        "the ends after the refused drop"
    );
    // Once boomdrive confirms them, the drop takes the document away.
    world.confirm_every("boomdrive");
    let answer = world.engine().drop_place(&id, false);
    ensure!(
        answer.refusal().is_none(),
        "the drop once confirmed: {answer:?}"
    );
    ensure!(tidied(&world).is_empty(), "the document after its drop");
    Ok(())
}

fn launched_again(_: &()) -> Outcome {
    let world = World::new();
    let id = landed_away(&world, "one")?;
    let before = tidied(&world);
    let mut again = launch("fix", "one", Some("mend it again"));
    again.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&again))?;
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "the place launched again"
    );
    ensure!(world.place.exists(&id.0), "the place's worktree made again");
    let after = tidied(&world);
    ensure_eq!(after.len(), 1, "tidied documents");
    ensure_eq!(after[0].ends, before[0].ends, "the tidied document's ends");
    ensure!(
        after[0]
            .ends
            .iter()
            .all(|end| end.pending(&after[0].place, &world.owing()) == vec!["ops".to_string()]),
        "the tidied document's ends are not all pending for ops"
    );
    Ok(())
}

/// The ends an inbox's answer collected, by what ended.
pub(crate) fn collected(answer: &Answer) -> Result<Vec<String>, String> {
    match answer {
        Answer::Inbox { ends, .. } => Ok(ends
            .iter()
            .map(|collected| {
                format!(
                    "{}--{} {}",
                    collected.kind,
                    collected.name,
                    flume_core::what_ended(&collected.end.end.of)
                )
            })
            .collect()),
        other => Err(format!("the inbox answered {other:?}")),
    }
}

/// The end a wait answered and whether the wait delivered it; none while
/// still waiting.
fn waited(answer: &Answer) -> Result<Option<(EndStatus, bool)>, String> {
    match answer {
        Answer::Waited { end, delivered, .. } => Ok(end.clone().map(|end| (end, *delivered))),
        other => Err(format!("the wait answered {other:?}")),
    }
}

/// The recipients and the means each hand-over of an end went by.
fn deliveries(end: &EndStatus) -> Vec<(String, DeliveredBy)> {
    end.deliveries
        .iter()
        .map(|delivery| (delivery.recipient.clone(), delivery.by))
        .collect()
}

fn collected_after_the_tidy(_: &()) -> Outcome {
    let world = World::new();
    landed_away(&world, "one")?;
    let kept = tidied(&world);
    ensure_eq!(kept.len(), 1, "tidied documents");
    let landed = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    ensure_eq!(
        collected(&world.engine().inbox("ops", None, true))?,
        vec![
            "fix--one code delivered".to_string(),
            format!("fix--one submission landed {landed}"),
        ],
        "what ops collected"
    );
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent to nobody"
    );
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "the document kept once every end was collected"
    );
    ensure!(
        collected(&world.engine().inbox("ops", None, true))?.is_empty(),
        "a second inbox gave something"
    );
    Ok(())
}

fn a_restarted_recipient_waits_again(_: &()) -> Outcome {
    restarted_and_waited().map(|_| ())
}

/// A restarted recipient waits again: the landing is handed to `ops` by its
/// wait, and is still pending for it.
fn restarted_and_waited() -> Result<(World, PlaceId), String> {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Working);
    let id = fix_for_ops(&world, "one")?;
    let first = world
        .engine()
        .wait(&id, &WaitFor::Submission, "ops", Some(10), true);
    ensure!(waited(&first)?.is_none(), "the first wait: {first:?}");
    ensure_eq!(first.exit(), 3, "the first wait's exit");
    world.terminal.remove_session("ops");
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place's own document");
    world.terminal.add_session("ops", AgentState::Working);
    world.host.log.clear();
    let again = world
        .engine
        .wait(&id, &WaitFor::Submission, "ops", Some(10), false);
    ensure_eq!(world.host.log.count("sleep"), 0, "the wait slept");
    let (end, delivered) = waited(&again)?.ok_or("still waiting")?;
    let landed = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    ensure!(
        matches!(&end.end.of, EndOf::Submission { verdict: Verdict::Landed { commit, .. }, .. } if *commit == landed),
        "the end answered: {:?}",
        end.end.of
    );
    ensure!(delivered, "the wait did not hand it over");
    ensure_eq!(again.exit(), 0, "the wait's exit");
    ensure_eq!(
        deliveries(&end),
        vec![("ops".to_string(), DeliveredBy::Wait)],
        "the landing's hand-overs"
    );
    let landing = landing_of(&world, &id)?;
    ensure!(
        landing
            .deliveries
            .iter()
            .any(|handover| handover.recipient == "ops")
            && landing.pending_for == vec!["ops".to_string()],
        "the landing as status gives it: {landing:?}"
    );
    Ok((world, id))
}

/// The landing of the place as status gives it.
fn landing_of(world: &World, id: &PlaceId) -> Result<EndStatus, String> {
    world
        .status(id)?
        .ends
        .into_iter()
        .find(|end| matches!(end.end.of, EndOf::Submission { .. }))
        .ok_or("no landing in status".into())
}

/// A wait that confirms: the recipient, owed nothing before the landing,
/// runs the wait again with `--confirm`, and its position stands at the
/// landing's number, the wait's hand-over and its confirm recorded together
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn a_wait_that_confirms(_: &()) -> Outcome {
    let (world, id) = restarted_and_waited()?;
    world.confirm("ops", "fix--one", &["stage/code/1/delivered"])?;
    world.host.advance(60);
    let confirmed = world
        .engine()
        .wait(&id, &WaitFor::Submission, "ops", Some(10), true);
    let (end, delivered) = waited(&confirmed)?.ok_or("still waiting")?;
    ensure!(
        delivered
            && matches!(
                &end.end.of,
                EndOf::Submission {
                    verdict: Verdict::Landed { .. },
                    ..
                }
            ),
        "the wait that confirms: {confirmed:?}"
    );
    ensure!(
        end.pending_for.is_empty(),
        "pending for {:?}",
        end.pending_for
    );
    let landing = landing_of(&world, &id)?;
    ensure_eq!(
        deliveries(&landing),
        vec![
            ("ops".to_string(), DeliveredBy::Wait),
            ("ops".to_string(), DeliveredBy::Wait)
        ],
        "the landing's hand-overs"
    );
    let now = world.host.now();
    let owing = world.owing();
    let delivery = owing
        .deliveries
        .values()
        .find(|delivery| delivery.key.ends_with("/submission/1/landed"))
        .ok_or("no delivery of the landing")?;
    ensure_eq!(
        (
            delivery.confirmed.clone(),
            delivery.handovers.last().map(|handover| handover.at)
        ),
        (
            vec![ConfirmedBy {
                recipient: "ops".into(),
                at: now
            }],
            Some(now)
        ),
        "the confirmation and the hand-over it was recorded with"
    );
    ensure_eq!(
        owing
            .position(LOCAL_DRIVE, "ops")
            .map(|position| position.number),
        Some(delivery.number),
        "ops's position at the landing's number"
    );
    Ok(())
}

fn the_timeout(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for_ops(&world, "one")?;
    let began = world.host.now();
    let answer = world
        .engine()
        .wait(&id, &WaitFor::Stage("code".into()), "ops", Some(60), true);
    ensure!(waited(&answer)?.is_none(), "the wait: {answer:?}");
    ensure_eq!(answer.exit(), 3, "the wait's exit");
    ensure_eq!(world.host.now() - began, 60, "how long the wait followed");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    ensure!(
        world
            .status(&id)?
            .ends
            .iter()
            .all(|end| end.deliveries.is_empty()),
        "a delivery recorded"
    );
    Ok(())
}

fn a_wait_reads_an_end_delivered(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices to ops");
    world.confirm("ops", "fix--one", &["stage/code/1/delivered"])?;
    let answer = world
        .engine()
        .wait(&id, &WaitFor::Stage("code".into()), "ops", Some(10), true);
    let (end, delivered) = waited(&answer)?.ok_or("still waiting")?;
    ensure!(!delivered, "the wait handed over an end confirmed before");
    ensure_eq!(answer.exit(), 0, "the wait's exit");
    ensure_eq!(
        deliveries(&end),
        vec![("ops".to_string(), DeliveredBy::Notice)],
        "the deliveries"
    );
    let other = world.engine().wait(
        &id,
        &WaitFor::Stage("code".into()),
        "planner",
        Some(10),
        true,
    );
    let (end, delivered) = waited(&other)?.ok_or("still waiting")?;
    ensure!(!delivered, "a wait delivered to a recipient not named");
    ensure_eq!(end.deliveries.len(), 1, "deliveries after another's wait");
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices to ops");
    Ok(())
}

/// Every call a seam's fake logged, but the store's.
fn seam_calls(world: &World) -> Vec<String> {
    [
        &world.history.log,
        &world.place.log,
        &world.kinds.log,
        &world.change.log,
        &world.terminal.log,
        &world.agent.log,
        &world.queue.log,
        &world.resolver.log,
    ]
    .iter()
    .flat_map(|log| log.calls())
    .collect()
}

/// Clears every seam's fake's log, the store's among them.
fn clear_calls(world: &World) {
    for log in [
        &world.history.log,
        &world.place.log,
        &world.kinds.log,
        &world.change.log,
        &world.terminal.log,
        &world.agent.log,
        &world.queue.log,
        &world.resolver.log,
        &world.store.log,
        &world.drives.host().log,
    ] {
        log.clear();
    }
}

fn a_wait_under_a_watch(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    world.engine.settle_every(30);
    deliver_fix(&world, &id);
    clear_calls(&world);
    let first = world
        .engine()
        .wait(&id, &WaitFor::Stage("code".into()), "ops", Some(20), true);
    ensure!(waited(&first)?.is_none(), "the first wait: {first:?}");
    ensure_eq!(
        seam_calls(&world),
        Vec::<String>::new(),
        "calls but the store's"
    );
    ensure!(
        world.drives.host().log.count("record_count") > 0,
        "the store was not read"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code moved without the watch"
    );
    world.engine.settle_every(30);
    clear_calls(&world);
    let second = world
        .engine()
        .wait(&id, &WaitFor::Stage("code".into()), "ops", Some(20), true);
    ensure_eq!(
        seam_calls(&world),
        Vec::<String>::new(),
        "calls but the store's"
    );
    let (end, delivered) = waited(&second)?.ok_or("still waiting")?;
    ensure!(
        delivered
            && matches!(
                end.end.of,
                EndOf::Stage {
                    state: StageState::Delivered,
                    ..
                }
            ),
        "the wait after the watch's settle: {second:?}"
    );
    Ok(())
}

/// A wait attended under any terminal: no caller keeps watch, so a wait
/// settles the places where something is pending before each reading
/// (a-settle-reads-only-the-places-where-something-is-pending).
fn a_wait_attended(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    let answer = world
        .engine()
        .wait(&id, &WaitFor::Stage("code".into()), "ops", Some(20), true);
    let (end, delivered) = waited(&answer)?.ok_or("still waiting")?;
    ensure!(
        delivered
            && matches!(
                end.end.of,
                EndOf::Stage {
                    state: StageState::Delivered,
                    ..
                }
            ),
        "the wait: {answer:?}"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "the place submitted");
    Ok(())
}

fn a_wait_refused(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for_ops(&world, "one")?;
    let engine = world.engine();
    let none = engine.wait(
        &World::id("fix", "none"),
        &WaitFor::Submission,
        "ops",
        Some(10),
        true,
    );
    ensure!(refused(&none)?.contains("no place"), "{none:?}");
    ensure_eq!(none.exit(), 1, "the refusal's exit");
    let stage = engine.wait(&id, &WaitFor::Stage("review".into()), "ops", Some(10), true);
    ensure!(refused(&stage)?.contains("no stage review"), "{stage:?}");
    world.begun("notes", None, "two")?;
    let two = World::id("notes", "two");
    let submission = engine.wait(&two, &WaitFor::Submission, "ops", Some(10), true);
    ensure!(
        refused(&submission)?.contains("does not land"),
        "{submission:?}"
    );
    Ok(())
}

/// Two fixes for `ops`, each with its code delivered and its submission
/// held, while no session is named `ops`.
fn two_pending(world: &World) -> Result<(), String> {
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    for name in ["one", "two"] {
        let id = fix_for_ops(world, name)?;
        deliver_fix(world, &id);
        world.settle(&id);
    }
    Ok(())
}

fn collected_after_a_restart(_: &()) -> Outcome {
    let world = World::new();
    two_pending(&world)?;
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent to nobody"
    );
    world.engine().status(None);
    ensure!(
        collected(&world.engine().inbox("planner", None, true))?.is_empty(),
        "another recipient's inbox collected"
    );
    world.engine.settle_every(30);
    world.terminal.add_session("ops", AgentState::Working);
    let answer = world.engine().inbox("ops", None, false);
    ensure_eq!(
        collected(&answer)?,
        vec![
            "fix--one code delivered".to_string(),
            "fix--two code delivered".to_string(),
        ],
        "what ops collected"
    );
    let Answer::Inbox { ends, .. } = &answer else {
        return Err("no inbox".into());
    };
    for collected in ends {
        ensure!(
            matches!(&collected.end.end.of, EndOf::Stage { end, .. } if end.head.is_some()),
            "an end not whole: {collected:?}"
        );
        ensure_eq!(
            deliveries(&collected.end),
            vec![("ops".to_string(), DeliveredBy::Inbox)],
            "the deliveries"
        );
        ensure_eq!(
            collected.end.key.to_string(),
            "stage/code/1/delivered",
            "the end's key"
        );
    }
    for name in ["one", "two"] {
        let status = world.status(&World::id("fix", name))?;
        ensure!(
            status
                .ends
                .iter()
                .all(|end| end.pending_for == vec!["ops".to_string()]),
            "pending after the inbox: {:?}",
            status.ends
        );
    }
    ensure_eq!(
        collected(&world.engine().inbox("ops", None, false))?,
        vec![
            "fix--one code delivered".to_string(),
            "fix--two code delivered".to_string(),
        ],
        "what a second inbox gave"
    );
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent besides the inbox"
    );
    Ok(())
}

/// Collected and confirmed: an inbox with `--confirm` gives every end owed
/// to its recipient and moves its position to the later one's number, and
/// the next inbox gives nothing
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
fn collected_and_confirmed(_: &()) -> Outcome {
    let world = World::new();
    two_pending(&world)?;
    world.engine.settle_every(30);
    world.terminal.add_session("ops", AgentState::Working);
    collected(&world.engine().inbox("ops", None, false))?;
    let answer = world.engine().inbox("ops", None, true);
    ensure_eq!(
        collected(&answer)?,
        vec![
            "fix--one code delivered".to_string(),
            "fix--two code delivered".to_string(),
        ],
        "what ops collected and confirmed"
    );
    for name in ["one", "two"] {
        let status = world.status(&World::id("fix", name))?;
        ensure!(
            status.ends.iter().all(|end| end.pending_for.is_empty()),
            "pending after the inbox that confirms: {:?}",
            status.ends
        );
    }
    let later = world
        .delivery_key("fix--two", "stage/code/1/delivered")
        .ok_or("no delivery of fix--two's code")?;
    let owing = world.owing();
    ensure_eq!(
        owing
            .position(LOCAL_DRIVE, "ops")
            .map(|position| position.key.clone()),
        Some(later),
        "ops's position, moved to the later end's number"
    );
    ensure!(
        matches!(&answer, Answer::Inbox { ends, left_owed, .. }
            if left_owed.is_empty() && ends.iter().all(|collected| collected.confirmed)),
        "each end confirmed by this call: {answer:?}"
    );
    ensure!(
        collected(&world.engine().inbox("ops", None, false))?.is_empty(),
        "a third inbox gave something"
    );
    Ok(())
}

fn two_inboxes_at_once(_: &()) -> Outcome {
    let world = World::new();
    two_pending(&world)?;
    world.engine.settle_every(30);
    let other = Arc::new(Mutex::new(None));
    let engine = world.engine();
    let into = other.clone();
    world.drive.before_next_commit(move || {
        let answer = engine.inbox("ops", None, true);
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(answer);
    });
    let first = collected(&world.engine().inbox("ops", None, true))?;
    let second = other
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or("the second inbox did not run")?;
    let both = vec![
        "fix--one code delivered".to_string(),
        "fix--two code delivered".to_string(),
    ];
    ensure_eq!(first, both, "what the first inbox gave");
    ensure_eq!(collected(&second)?, both, "what the second inbox gave");
    for name in ["one", "two"] {
        for end in world.status(&World::id("fix", name))?.ends {
            ensure!(
                end.pending_for.is_empty() && !end.deliveries.is_empty(),
                "{name}'s end after both inboxes: {end:?}"
            );
        }
    }
    ensure!(
        collected(&world.engine().inbox("ops", None, false))?.is_empty(),
        "a third inbox gave something"
    );
    Ok(())
}

const PLANNER: &str = "madswan/planner";

/// A fix named `name` launched for `recipient` and begun.
fn fix_for(world: &World, name: &str, recipient: &str) -> Result<PlaceId, String> {
    let mut launch = launch("fix", name, Some("mend it"));
    launch.recipients = vec![recipient.into()];
    launched(&world.engine.launch(&launch))?;
    let id = World::id("fix", name);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        format!("{name}'s code")
    );
    Ok(id)
}

/// A source gives `address` the standing agent `agent`, in `session` where
/// given, its stream its address's.
fn stands(world: &World, address: &str, agent: &str, session: Option<&str>) {
    world.host.set_standing(
        address,
        Some(StandingAgent {
            source: "acme".into(),
            agent: agent.into(),
            session: session.map(str::to_string),
            answers: None,
            answerer: false,
        }),
    );
}

/// The planner stands as `madswan-planner` in the session `madswan`, of
/// the stream `madswan` the host declares.
fn planner_stands(world: &World) {
    world.host.set_stream("madswan", Some(Stream::default()));
    stands(world, PLANNER, "madswan-planner", Some("madswan"));
}

/// A fix named `name` for the planner, launched, begun and delivered, its
/// submission held, and settled.
fn delivered_for_planner(world: &World, name: &str) -> Result<PlaceId, String> {
    let id = fix_for(world, name, PLANNER)?;
    deliver_fix(world, &id);
    world.settle(&id);
    Ok(id)
}

/// Who each end of the place stands pending for.
fn pending(world: &World, id: &PlaceId) -> Result<Vec<Vec<String>>, String> {
    Ok(ends(world, id)?
        .into_iter()
        .map(|end| end.pending_for)
        .collect())
}

fn a_standing_agent_waiting(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    let at = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = delivered_for_planner(&world, "one")?;
    ensure_eq!(
        world.terminal.notices(&at),
        vec![world.told_of(&delivered("one"), PLANNER)],
        "the notices to the standing agent"
    );
    ensure_eq!(
        world.terminal.notices(PLANNER),
        Vec::<String>::new(),
        "notices to a session named by the address"
    );
    let ends = ends(&world, &id)?;
    let end = ends.first().ok_or("no end recorded")?;
    ensure_eq!(
        end.deliveries
            .iter()
            .map(|delivery| (delivery.recipient.as_str(), delivery.at, delivery.by))
            .collect::<Vec<_>>(),
        vec![(PLANNER, world.host.now(), DeliveredBy::Notice)],
        "the hand-over recorded"
    );
    ensure_eq!(
        end.pending_for,
        vec![PLANNER.to_string()],
        "pending for, handed by notice"
    );
    ensure_eq!(world.store.places(), vec![id], "the places on the host");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

/// A notice into a standing agent confirms as the address the end was owed
/// under, which the agent's own name in its pane is not: the command the
/// notice names delivers the end, and a confirm as the pane's name is
/// refused
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
fn a_notice_names_its_recipient(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    let at = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = delivered_for_planner(&world, "one")?;
    let notices = world.terminal.notices(&at);
    let [notice] = notices.as_slice() else {
        return Err(format!("the notices to the standing agent: {notices:?}"));
    };
    let (_, recipient) = notice
        .rsplit_once("flume inbox --recipient ")
        .ok_or(format!("the notice names no inbox: {notice}"))?;
    ensure_eq!(recipient, PLANNER, "the recipient the notice names");
    let key = vec![world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery of code's end")?];
    ensure!(
        matches!(world.engine().confirm(&at, &key), Answer::Refused { .. }),
        "a confirm as the pane's own name {at} was taken"
    );
    ensure!(
        matches!(
            world.engine().confirm(recipient, &key),
            Answer::Confirmed { .. }
        ),
        "a confirm as the address the notice names was refused"
    );
    ensure_eq!(
        ends(&world, &id)?
            .into_iter()
            .map(|end| end.pending_for)
            .collect::<Vec<_>>(),
        vec![Vec::<String>::new()],
        "pending once the address confirmed"
    );
    Ok(())
}

fn a_send_to_a_standing_agent_with_no_answer(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    let at = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    world
        .terminal
        .unanswer_sends_to(&at, Some("no answer within its bound"));
    let id = delivered_for_planner(&world, "one")?;
    world.terminal.unanswer_sends_to(&at, None);
    let line = world.told_of(&delivered("one"), PLANNER);
    let handed = || -> Result<Vec<(String, Seconds, DeliveredBy)>, String> {
        Ok(ends(&world, &id)?
            .into_iter()
            .flat_map(|end| end.deliveries)
            .map(|delivery| (delivery.recipient, delivery.at, delivery.by))
            .collect())
    };
    let once = vec![(PLANNER.to_string(), world.host.now(), DeliveredBy::Notice)];
    ensure_eq!(world.terminal.notices(&at), vec![line.clone()], "typed");
    ensure_eq!(handed()?, once, "the hand-over once its send had no answer");
    ensure!(
        Claims::read(&*world.claims)?.is_empty(),
        "a claim of the unanswered send stands"
    );
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(world.terminal.notices(&at).len(), 1, "typed a minute later");
    world.host.advance(9 * 60);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices(&at),
        vec![line.clone(), line],
        "typed after ten minutes unread"
    );
    ensure_eq!(handed()?, once, "the hand-overs at the end");
    Ok(())
}

fn a_standing_agent_asking(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    let at = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Asking);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = delivered_for_planner(&world, "one")?;
    ensure!(
        world.terminal.notices(&at).is_empty(),
        "a notice sent into a question"
    );
    ensure_eq!(
        pending(&world, &id)?,
        vec![vec![PLANNER.to_string()]],
        "pending while it asks"
    );
    world.terminal.set_session_state(&at, AgentState::Waiting);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices(&at),
        vec![world.told_of(&delivered("one"), PLANNER)],
        "the notices once it waits"
    );
    Ok(())
}

fn no_agent_of_the_name(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    let other = world
        .terminal
        .add_agent(Some("madswan"), "madswan-ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = delivered_for_planner(&world, "one")?;
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent: {:?}",
        world.terminal.every_notice()
    );
    ensure!(
        world.terminal.notices(&other).is_empty(),
        "a notice to an agent of another name"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "the place submitted");
    let ends = ends(&world, &id)?;
    ensure!(!ends.is_empty(), "no end recorded");
    for end in &ends {
        ensure_eq!(end.pending_for, vec![PLANNER.to_string()], "pending");
        ensure!(end.deliveries.is_empty(), "a delivery claimed");
    }
    Ok(())
}

fn two_agents_of_the_name(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    let first = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    let second = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = delivered_for_planner(&world, "one")?;
    world.settle(&id);
    ensure!(
        world.terminal.notices(&first).is_empty() && world.terminal.notices(&second).is_empty(),
        "a notice to one of two of the name"
    );
    ensure_eq!(
        pending(&world, &id)?,
        vec![vec![PLANNER.to_string()]],
        "pending"
    );
    Ok(())
}

fn an_agent_revived_under_its_name(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    let first = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    let one = delivered_for_planner(&world, "one")?;
    ensure_eq!(
        world.terminal.notices(&first),
        vec![world.told_of(&delivered("one"), PLANNER)],
        "the first agent's notices"
    );
    world.reads(PLANNER);
    world.terminal.remove_agent(&first);
    let revived = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    ensure!(revived != first, "the revived agent shares its key");
    delivered_for_planner(&world, "two")?;
    world.settle(&one);
    ensure_eq!(
        world.terminal.notices(&revived),
        vec![world.told_of(&delivered("two"), PLANNER)],
        "the revived agent's notices"
    );
    ensure_eq!(
        world.terminal.notices(&first).len(),
        1,
        "the removed agent's notices"
    );
    Ok(())
}

fn the_session_from_the_addresss_stream(_: &()) -> Outcome {
    let world = World::new();
    let other = world.other_terminal("other");
    world.host.set_stream(
        "w",
        Some(Stream {
            session: Some("w-main".into()),
            ..Stream::default()
        }),
    );
    world.host.set_display("w", Some("other"), None, None);
    stands(&world, "w/planner", "w-planner", None);
    let wrong = world
        .terminal
        .add_agent(Some("w-main"), "w-planner", AgentState::Waiting);
    let at = other.add_agent(Some("w-main"), "w-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for(&world, "one", "w/planner")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(
        other.notices(&at),
        vec![world.told_of(&delivered("one"), "w/planner")],
        "the notices in w's terminal"
    );
    ensure!(
        world.terminal.notices(&wrong).is_empty(),
        "a notice in a terminal not the stream's"
    );
    ensure_eq!(
        other.log.of("agents_in"),
        vec!["agents_in w-main".to_string()],
        "the parts w's terminal was asked for"
    );
    ensure_eq!(
        world.terminal.log.count("agents_in"),
        0,
        "the host's own terminal asked"
    );
    Ok(())
}

fn the_default_streams_own_session(_: &()) -> Outcome {
    let world = World::new();
    stands(&world, "default/planner", "w-planner", None);
    let elsewhere = world
        .terminal
        .add_agent(Some("w"), "w-planner", AgentState::Waiting);
    let at = world
        .terminal
        .add_agent(None, "w-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for(&world, "one", "default/planner")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices(&at),
        vec![world.told_of(&delivered("one"), "default/planner")],
        "the notices in the terminal's own part"
    );
    ensure!(
        world.terminal.notices(&elsewhere).is_empty(),
        "a notice in a part not the default stream's"
    );
    ensure_eq!(
        world.terminal.log.of("agents_in"),
        vec!["agents_in own".to_string()],
        "the parts asked"
    );
    Ok(())
}

fn a_stream_not_declared(_: &()) -> Outcome {
    let world = World::new();
    stands(&world, "gone/planner", "madswan-planner", None);
    let at = world
        .terminal
        .add_agent(Some("gone"), "madswan-planner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for(&world, "one", "gone/planner")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("agents_in"), 0, "parts asked");
    ensure!(
        world.terminal.notices(&at).is_empty(),
        "a notice in a stream the host does not declare"
    );
    ensure_eq!(
        pending(&world, &id)?,
        vec![vec!["gone/planner".to_string()]],
        "pending"
    );
    Ok(())
}

fn the_inbox_collects_for_a_standing_address(_: &()) -> Outcome {
    let world = World::new();
    planner_stands(&world);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = delivered_for_planner(&world, "one")?;
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent while the agent is away"
    );
    ensure_eq!(
        collected(&world.engine().inbox(PLANNER, None, false))?,
        vec!["fix--one code delivered".to_string()],
        "what the inbox collected"
    );
    for end in world.status(&id)?.ends {
        ensure_eq!(
            deliveries(&end),
            vec![(PLANNER.to_string(), DeliveredBy::Inbox)],
            "the hand-overs"
        );
        ensure_eq!(
            end.pending_for,
            vec![PLANNER.to_string()],
            "pending for, handed by the inbox"
        );
    }
    let at = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    world.settle(&id);
    ensure!(
        world.terminal.notices(&at).is_empty(),
        "a notice of an end the inbox collected"
    );
    Ok(())
}

/// talk's lost end as held state records it, and the notices sent to
/// `ops`.
fn talks_lost_end(world: &World, id: &PlaceId) -> Result<(StageEnd, Vec<String>), String> {
    let held = world.held(id).ok_or("no held state")?;
    let end = held
        .ends
        .iter()
        .find_map(|end| match &end.of {
            EndOf::Stage {
                stage,
                state: StageState::Lost,
                end,
                ..
            } if stage == "talk" => Some(StageEnd::clone(end)),
            _ => None,
        })
        .ok_or("no lost end of talk is recorded")?;
    Ok((end, world.terminal.notices("ops")))
}

fn a_lost_talk_with_a_bare_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&talk(1));
    world.engine().settle(None);
    let (end, notices) = talks_lost_end(&world, &id)?;
    ensure!(
        end.left_in_pane,
        "talk's lost end does not say an agent was left"
    );
    ensure_eq!(
        notices,
        vec![world.told_of(
            "flume: research--one (weigh the options) talk lost, and flume left the agent the terminal brought back in its pane [stage/talk/1/lost]; read: flume inbox", "ops"
        )],
        "the notices to ops"
    );
    Ok(())
}

fn a_lost_talk_with_no_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    world.terminal.kill(&talk(1));
    world.settle(&id);
    let (end, notices) = talks_lost_end(&world, &id)?;
    ensure!(!end.left_in_pane, "talk's lost end says an agent was left");
    ensure_eq!(
        notices,
        vec![world.told_of(
            "flume: research--one (weigh the options) talk lost [stage/talk/1/lost]; read: flume inbox", "ops"
        )],
        "the notices to ops"
    );
    Ok(())
}

/// The places the inbox gave as waiting on its recipient.
fn waiting(answer: &Answer) -> Result<Vec<WaitingPlace>, String> {
    match answer {
        Answer::Inbox { waiting, .. } => Ok(waiting.clone()),
        other => Err(format!("the inbox answered {other:?}")),
    }
}

/// The key of construct's first start, ended short.
fn construct_short() -> EndKey {
    "stage/construct/1/ended-short".parse().expect("a key")
}

fn a_question_collected_then_a_restart(_: &()) -> Outcome {
    let world = World::new();
    let (id, asked) = construct_asks(&world, "plan", &["ops"], None)?;
    let first = world.engine().inbox("ops", None, true);
    ensure_eq!(
        collected(&first)?,
        vec!["change--plan construct needs an answer".to_string()],
        "what ops collected first"
    );
    let before = world.held(&id);
    let again = world.engine().inbox("ops", None, true);
    ensure!(collected(&again)?.is_empty(), "the restart collected again");
    ensure_eq!(world.held(&id), before, "the second inbox wrote the place");
    let waits = waiting(&again)?;
    ensure_eq!(waits.len(), 1, "the places waiting on ops: {waits:?}");
    let place = &waits[0];
    ensure_eq!(
        (
            place.place.clone(),
            place.kind.as_str(),
            place.name.as_str(),
            place.brief.as_deref()
        ),
        (id.clone(), "change", "plan", Some("plan it")),
        "the place"
    );
    ensure_eq!(
        (
            place.waiting_on.act,
            place.waiting_on.stage.as_deref(),
            place.waiting_on.why
        ),
        (Act::Retry, Some("construct"), Waits::Answer),
        "the move"
    );
    ensure!(
        place.waiting_on.since.is_some_and(|since| since >= asked),
        "since when: {:?}",
        place.waiting_on.since
    );
    let stop_short = place.stop_short.clone().ok_or("no stop-short")?;
    ensure_eq!(
        (
            stop_short.words.as_deref(),
            stop_short.needs,
            stop_short.key,
            stop_short.addressee
        ),
        (
            Some("Which design does the brief mean?"),
            Some(StopKind::NeedsAnswer),
            construct_short(),
            None
        ),
        "the stop-short"
    );
    ensure!(
        waiting(&world.engine().inbox("planner", None, true))?.is_empty(),
        "another recipient's inbox gives the place"
    );
    Ok(())
}

fn the_inbox_of_the_role_asked(_: &()) -> Outcome {
    let world = World::new();
    east_and_west(&world);
    answerer_behind(&world, "east");
    let (id, _) = asks_in_east(&world, &["east/planner"], Some("ops"))?;
    let waits = waiting(&world.engine.inbox("east/ops", None, true))?;
    let place = waits.iter().find(|place| place.place == id).ok_or(format!(
        "east/ops's inbox gives no waiting place: {waits:?}"
    ))?;
    ensure_eq!(
        place
            .stop_short
            .as_ref()
            .and_then(|stop_short| stop_short.addressee.clone()),
        Some("east/ops".to_string()),
        "the stop-short's addressee"
    );
    ensure_eq!(place.stream.as_str(), "east", "the place's stream");
    ensure!(
        waiting(&world.engine.inbox("east/design", None, true))?
            .iter()
            .all(|place| place.place != id),
        "a role neither asked nor a recipient is given the place"
    );
    Ok(())
}

fn the_answerers_waiting_places(_: &()) -> Outcome {
    let world = World::new();
    east_and_west(&world);
    answerer_behind(&world, "east");
    world.terminal.add_session("ops", AgentState::Waiting);
    world.host.set_recipient(None);
    world.terminal.set_session(Some("ops"));
    let (id, _) = asks_in_east(&world, &[], None)?;
    ensure!(
        waiting(&world.engine.inbox("east/operator", None, true))?
            .iter()
            .all(|place| place.place != id),
        "the answerer is given a place that has not stalled"
    );
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    let held = world.held(&id).ok_or("no place")?;
    ensure!(
        !held.place.recipients.contains(&"east/operator".to_string()),
        "the answerer is a recipient: {:?}",
        held.place.recipients
    );
    let waits = waiting(&world.engine.inbox("east/operator", None, true))?;
    let place = waits.iter().find(|place| place.place == id).ok_or(format!(
        "the answerer's inbox gives no waiting place: {waits:?}"
    ))?;
    ensure_eq!(
        place
            .stop_short
            .as_ref()
            .map(|stop_short| stop_short.key.clone()),
        Some(construct_short()),
        "the stop-short's key"
    );
    Ok(())
}

/// A brief whose first line runs past what a notice gives of it.
const LONG_BRIEF: &str = "Every question a place asks reaches someone who answers it, whichever stream asked\n\nThe rest of the brief.";

/// [`LONG_BRIEF`]'s first line as a notice gives it: cut at 60
/// characters, the ellipsis saying where.
const CUT_BRIEF: &str = "Every question a place asks reaches someone who answers it,…";

/// The change `every-question` launched for `ops` with [`LONG_BRIEF`] and
/// begun.
fn every_question(world: &World) -> Result<PlaceId, String> {
    let mut change = launch("change", "every-question", Some(LONG_BRIEF));
    change.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&change))?;
    let id = World::id("change", "every-question");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::Begun),
        "construct"
    );
    Ok(id)
}

fn a_stop_shorts_notice(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = every_question(&world)?;
    let construct = World::identity("change", "every-question", "construct", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    let asked = world.host.now();
    let answer = world.engine.needs(
        &construct.to_string(),
        &secret.0,
        "Which design does the brief mean?\nThe brief names two.",
        StopKind::NeedsAnswer,
    );
    ensure!(answer.refusal().is_none(), "the stop-short: {answer:?}");
    world.settle(&id);
    ensure!(
        CUT_BRIEF.trim_end_matches('…').chars().count() <= 60,
        "the brief given is longer than 60 characters"
    );
    let notices = world.terminal.notices("ops");
    let token = world
        .held(&id)
        .and_then(|held| held.place.token)
        .ok_or("the place holds no token")?;
    ensure_eq!(
        notices,
        vec![format!(
            "flume: 1 waits for ops. change--every-question ({CUT_BRIEF}) construct needs an answer, its agent kept open for the answer until {}. Read it: flume inbox --recipient ops",
            asked + flume_core::KEEP_OPEN
        )],
        "the notices to ops"
    );
    ensure!(
        delivery_under(
            &world,
            &format!("change--every-question/{token}/stage/construct/1/ended-short")
        )
        .is_some(),
        "no delivery of the stop-short under its key"
    );
    Ok(())
}

fn a_deliverys_notice(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = every_question(&world)?;
    write_change(&world, "every-question");
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![format!(
            "flume: 1 waits for ops. change--every-question ({CUT_BRIEF}) construct delivered. Read it: flume inbox --recipient ops"
        )],
        "the notices to ops"
    );
    Ok(())
}

fn a_sessions_own_inbox(_: &()) -> Outcome {
    let world = World::new();
    east_and_west(&world);
    answerer_behind(&world, "east");
    world.keep_watch();
    let (id, _) = asks_in_east(&world, &["east/planner"], None)?;
    world.host.set_recipient(Some("east/planner"));
    world.terminal.set_session(None);
    ensure!(
        world.engine.session_inbox()?.is_none(),
        "an inbox where no terminal names the session"
    );
    world.terminal.set_session(Some("ops"));
    let answer = world.engine.session_inbox()?.ok_or("no inbox")?;
    ensure!(
        matches!(&answer, Answer::Inbox { recipient, ends, waiting, .. }
            if recipient == "ops" && ends.is_empty() && waiting.is_empty()),
        "the session's inbox: {answer:?}"
    );
    let stop_short = ends(&world, &id)?
        .into_iter()
        .find(|end| matches!(end.end.of, EndOf::Stage { .. }))
        .ok_or("no stop-short")?;
    ensure!(
        stop_short.pending_for.contains(&"east/planner".to_string()),
        "the stop-short is no longer pending for east/planner: {:?}",
        stop_short.pending_for
    );
    Ok(())
}

fn a_restarted_sessions_words(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.set_session(Some("ops"));
    world.host.set_recipient(None);
    let (_, asked) = construct_asks(&world, "plan", &["ops"], None)?;
    collected(&world.engine().inbox("ops", None, true))?;
    let answer = world.engine.session_inbox()?.ok_or("no inbox")?;
    let words = flume_core::session_words(&answer).ok_or("no words")?;
    let until = asked + flume_core::KEEP_OPEN;
    for said in [
        "what waits on it, ops, from `flume inbox`".to_string(),
        "change--plan (plan it), in the stream default, waits on a retry of construct".to_string(),
        "Its stop-short stage/construct/1/ended-short needs an answer:".to_string(),
        "  Which design does the brief mean?".to_string(),
        format!("Its agent is kept open for the answer until {until}."),
        "- answer it, naming its key: flume retry change--plan --stage construct --answers stage/construct/1/ended-short --words \"<answer>\"".to_string(),
        "  or, while its agent is kept open: flume message change--plan --answers stage/construct/1/ended-short \"<answer>\"".to_string(),
        "- where what stands is right as it is: flume finish change--plan".to_string(),
        "- leave it: once it stalls, the answerer behind its stream has it.".to_string(),
    ] {
        ensure!(words.contains(&said), "{said:?} not in the words:\n{words}");
    }
    world.terminal.set_session(Some("lead"));
    let nothing = world.engine.session_inbox()?.ok_or("no inbox")?;
    ensure_eq!(
        flume_core::session_words(&nothing),
        None,
        "the words where nothing waits"
    );
    Ok(())
}

/// A fix named `name` launched for `recipients`, and begun.
pub(crate) fn fix_with(world: &World, name: &str, recipients: &[&str]) -> Result<PlaceId, String> {
    let mut launch = launch("fix", name, Some("mend it"));
    launch.recipients = recipients.iter().map(|name| name.to_string()).collect();
    launched(&world.engine.launch(&launch))?;
    let id = World::id("fix", name);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    Ok(id)
}

/// A fix as `fix_with` launches it, landed and tidied in one settle.
fn landed_with(world: &World, name: &str, recipients: &[&str]) -> Result<PlaceId, String> {
    let id = fix_with(world, name, recipients)?;
    deliver_fix(world, &id);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place's own document");
    Ok(id)
}

/// The notices of a first submission's landing sent to `to`.
fn landing_notices(world: &World, to: &str) -> usize {
    world.noticed(to, "[submission/1/landed]")
}

/// The end of the place keyed `key`, as status gives it.
pub(crate) fn end_keyed(world: &World, id: &PlaceId, key: &str) -> Result<EndStatus, String> {
    ends(world, id)?
        .into_iter()
        .find(|end| end.key.to_string() == key)
        .ok_or_else(|| format!("no end {key}"))
}

/// Whom the one tidied document on the host waits on.
pub(crate) fn kept_pending_for(world: &World) -> Result<Vec<String>, String> {
    let kept = tidied(world);
    ensure_eq!(kept.len(), 1, "tidied documents");
    match &kept[0].phase {
        Phase::Tidied { pending_for, .. } => Ok(pending_for.clone()),
        other => Err(format!("the document's phase: {other:?}")),
    }
}

/// Whether any role's run stands on the host.
pub(crate) fn any_run(world: &World) -> bool {
    world
        .store
        .places()
        .iter()
        .any(|place| world.held(place).is_some_and(|held| held.role.is_some()))
}

/// Kept for a recipient no pane holds: a place launched for `ops` and
/// `boomdrive`, which no pane holds, lands; `ops` has its notices and
/// confirms them, and status gives the tidied place pending for `boomdrive`
/// (flume-keeps-only-the-live-state-of-its-places).
fn kept_for_a_reader(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = landed_with(&world, "one", &["ops", "boomdrive"])?;
    ensure_eq!(landing_notices(&world, "ops"), 1, "ops's notice");
    world.confirm_every("ops");
    world.engine().settle(None);
    let status = world.status(&id)?;
    ensure!(
        matches!(&status.phase, Phase::Tidied { pending_for, .. } if pending_for == &vec!["boomdrive".to_string()]),
        "the tidied place's phase: {:?}",
        status.phase
    );
    Ok(())
}

/// A landing for a recipient no pane holds: a landing of a fix launched for
/// `ops` and `boomdrive`, which no pane holds, is one notice to `ops` and
/// none to `boomdrive`. Its document is kept with code's end and the
/// landing pending for both, until `ops` confirms them and `boomdrive`'s
/// inbox naming the place confirms them
/// (flume-keeps-only-the-live-state-of-its-places).
fn a_landing_for_a_reader(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = landed_with(&world, "one", &["ops", "boomdrive"])?;
    ensure_eq!(
        landing_notices(&world, "ops"),
        1,
        "ops's notices of the landing"
    );
    ensure!(
        world.terminal.notices("boomdrive").is_empty()
            && world
                .terminal
                .every_notice()
                .iter()
                .all(|(to, _)| to == "ops"),
        "a notice went elsewhere than ops: {:?}",
        world.terminal.every_notice()
    );
    let both = vec!["ops".to_string(), "boomdrive".to_string()];
    ensure_eq!(
        kept_pending_for(&world)?,
        both,
        "whom the document waits on"
    );
    for key in ["stage/code/1/delivered", "submission/1/landed"] {
        let end = end_keyed(&world, &id, key)?;
        ensure_eq!(end.pending_for, both, format!("whom {key} waits on"));
        ensure_eq!(
            deliveries(&end),
            vec![("ops".to_string(), DeliveredBy::Notice)],
            format!("{key}'s hand-overs")
        );
    }
    world.confirm_every("ops");
    let landed = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    ensure_eq!(
        collected(&world.engine().inbox("boomdrive", Some(&id), true))?,
        vec![
            "fix--one code delivered".to_string(),
            format!("fix--one submission landed {landed}"),
        ],
        "what boomdrive collected"
    );
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "the document kept once boomdrive collected"
    );
    Ok(())
}

/// A drop for a role and a reader: a drop of a fix launched for
/// `east/planner`, which acme declares with a run, and for `boomdrive`
/// records over/dropped pending for `boomdrive` alone. No notice is sent
/// and no run is woken, and its document is kept until `boomdrive`'s inbox
/// collects it (a-drop-or-a-done-makes-the-work-over).
fn a_drop_for_a_role_and_a_reader(_: &()) -> Outcome {
    let world = World::new();
    super::role_waking::configure_at(
        &world,
        "east/planner",
        "Read what is pending for you.",
        super::role_waking::planner_run(None, None),
    );
    let id = fix_with(&world, "one", &["east/planner", "boomdrive"])?;
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    world.engine().settle(None);
    ensure_eq!(
        kept_pending_for(&world)?,
        vec!["boomdrive".to_string()],
        "whom the document waits on"
    );
    ensure_eq!(
        end_keyed(&world, &id, "over/dropped")?.pending_for,
        vec!["boomdrive".to_string()],
        "whom the drop waits on"
    );
    ensure!(
        world.terminal.every_notice().is_empty(),
        "notices sent: {:?}",
        world.terminal.every_notice()
    );
    ensure!(!any_run(&world), "a run of east/planner was launched");
    ensure_eq!(
        collected(&world.engine().inbox("boomdrive", None, true))?,
        vec!["fix--one dropped: its caller dropped it".to_string()],
        "what boomdrive collected"
    );
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "the document kept once boomdrive collected"
    );
    ensure!(!any_run(&world), "a run of east/planner was launched");
    Ok(())
}

/// A drop for a role alone: the drop's end is read while an untracked file
/// keeps the place, then the tidy keeps no document.
fn a_drop_for_a_role_alone(_: &()) -> Outcome {
    let world = World::new();
    super::role_waking::configure_at(
        &world,
        "east/planner",
        "Read what is pending for you.",
        super::role_waking::planner_run(None, None),
    );
    let id = fix_with(&world, "one", &["east/planner"])?;
    world.place.set_holds(
        &id.0,
        Holds {
            untracked: vec!["scratch.txt".into()],
            ..Holds::default()
        },
    );
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    ensure_eq!(
        end_keyed(&world, &id, "over/dropped")?.pending_for,
        Vec::<String>::new(),
        "whom the drop waits on"
    );
    world.place.set_holds(&id.0, Holds::default());
    world.engine().settle(None);
    ensure!(world.held(&id).is_none(), "the dropped place's held state");
    ensure!(tidied(&world).is_empty(), "a document kept");
    ensure!(
        world.terminal.every_notice().is_empty(),
        "notices sent: {:?}",
        world.terminal.every_notice()
    );
    ensure!(!any_run(&world), "a run of east/planner was launched");
    Ok(())
}

/// A drop for a session in a pane: a drop of a fix launched for `ops`,
/// waiting in its pane, sends `ops` no notice. Its over/dropped is pending
/// for `ops`, and its document is kept until `ops`'s inbox collects it.
fn a_drop_for_a_session_in_a_pane(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = fix_for_ops(&world, "one")?;
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    world.engine().settle(None);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "ops's notices: {:?}",
        world.terminal.notices("ops")
    );
    ensure_eq!(
        kept_pending_for(&world)?,
        vec!["ops".to_string()],
        "whom the document waits on"
    );
    ensure_eq!(
        end_keyed(&world, &id, "over/dropped")?.pending_for,
        vec!["ops".to_string()],
        "whom the drop waits on"
    );
    ensure_eq!(
        collected(&world.engine().inbox("ops", None, true))?,
        vec!["fix--one dropped: its caller dropped it".to_string()],
        "what ops collected"
    );
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "the document kept once ops collected"
    );
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "ops's notices after: {:?}",
        world.terminal.notices("ops")
    );
    Ok(())
}

/// A done of a place whose kind does not land, launched for `boomdrive`,
/// records over/done pending for `boomdrive`, and its document is kept
/// until collected (a-drop-or-a-done-makes-the-work-over).
fn a_done(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "notes",
            false,
            vec![stage("work", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    let mut notes = launch("notes", "one", Some("do the work"));
    notes.recipients = vec!["boomdrive".into()];
    launched(&world.engine.launch(&notes))?;
    let id = World::id("notes", "one");
    world.settle(&id);
    let done = world.engine().done(&id, true);
    ensure!(done.refusal().is_none(), "the done: {done:?}");
    world.engine().settle(None);
    ensure_eq!(
        end_keyed(&world, &id, "over/done")?.pending_for,
        vec!["boomdrive".to_string()],
        "whom the done waits on"
    );
    ensure_eq!(
        kept_pending_for(&world)?,
        vec!["boomdrive".to_string()],
        "whom the document waits on"
    );
    ensure_eq!(
        collected(&world.engine().inbox("boomdrive", None, true))?,
        vec!["notes--one done: its caller said that it is done".to_string()],
        "what boomdrive collected"
    );
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "the document kept once boomdrive collected"
    );
    Ok(())
}

/// An inbox naming a place: of two fixes for `ops` and `boomdrive`, landed
/// and tidied, `boomdrive`'s inbox with `--confirm` naming the first
/// collects its ends alone and moves `boomdrive`'s position to its
/// landing's number. The second's ends and document stay until an inbox
/// names it by its document.
fn an_inbox_naming_a_place(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let one = landed_with(&world, "one", &["ops", "boomdrive"])?;
    let first = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let two = landed_with(&world, "two", &["ops", "boomdrive"])?;
    let second = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.confirm_every("ops");
    let answer = world.engine().inbox("boomdrive", Some(&one), true);
    ensure_eq!(
        collected(&answer)?,
        vec![
            "fix--one code delivered".to_string(),
            format!("fix--one submission landed {first}"),
        ],
        "what boomdrive's inbox naming fix--one collected"
    );
    let Answer::Inbox {
        ends, left_owed, ..
    } = &answer
    else {
        return Err(format!("the inbox answered {answer:?}"));
    };
    ensure!(
        ends[0].end.deliveries.iter().any(|delivery| {
            delivery.recipient == "boomdrive" && delivery.by == DeliveredBy::Inbox
        }),
        "the landing's deliveries: {:?}",
        ends[0].end.deliveries
    );
    ensure!(left_owed.is_empty(), "left owed: {left_owed:?}");
    let landing = world
        .delivery_key("fix--one", "submission/1/landed")
        .ok_or("no delivery of fix--one's landing")?;
    ensure_eq!(
        world
            .owing()
            .position(LOCAL_DRIVE, "boomdrive")
            .map(|position| position.key.clone()),
        Some(landing),
        "boomdrive's position, moved to the first's landing"
    );
    world.engine().settle(None);
    let kept = tidied(&world);
    ensure_eq!(kept.len(), 1, "tidied documents");
    ensure_eq!(
        kept[0].place.location.as_str(),
        two.0.as_str(),
        "the document that stays"
    );
    ensure_eq!(
        end_keyed(&world, &two, "submission/1/landed")?.pending_for,
        vec!["boomdrive".to_string()],
        "whom the second's landing waits on"
    );
    // Its document gone once collected, nothing stands under its name.
    refused(&world.engine().inbox("boomdrive", Some(&one), true))?;
    // The second, named by its document, `<location>@<at>`.
    let document = kept[0].place.id.clone();
    ensure!(
        document.0.starts_with(&format!("{}@", two.0)),
        "the document's name: {document}"
    );
    ensure_eq!(
        collected(&world.engine().inbox("boomdrive", Some(&document), true))?,
        vec![
            "fix--two code delivered".to_string(),
            format!("fix--two submission landed {second}"),
        ],
        "what boomdrive's inbox naming fix--two's document collected"
    );
    world.engine().settle(None);
    ensure!(tidied(&world).is_empty(), "a document kept");
    Ok(())
}

/// The number of the delivery under `key`, as the store of its drive holds
/// it.
fn number_of(world: &World, key: &str) -> Result<u64, String> {
    world
        .owing()
        .deliveries
        .get(key)
        .map(|delivery| delivery.number)
        .ok_or(format!("no delivery under {key}"))
}

/// A named place's end after another place's: fix A's code end, fix B's
/// code end and A's landing owed to `boomdrive`, whose position is none, in
/// the order of their numbers; its inbox with `--confirm` naming A gives
/// A's ends, moves its position to A's code end alone and names A's landing
/// left owed, B's code end staying owed
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn a_named_places_end_after_another_places(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    let a = fix_with(&world, "a", &["boomdrive"])?;
    let b = fix_with(&world, "b", &["boomdrive"])?;
    deliver_fix(&world, &a);
    world.settle(&a);
    deliver_fix(&world, &b);
    world.settle(&b);
    world.queue.decide(REPOSITORY, "fix/a", Plan::Land);
    world.settle(&a);
    let a_code = world
        .delivery_key("fix--a", "stage/code/1/delivered")
        .ok_or("no delivery of A's code")?;
    let b_code = world
        .delivery_key("fix--b", "stage/code/1/delivered")
        .ok_or("no delivery of B's code")?;
    let a_landing = world
        .delivery_key("fix--a", "submission/1/landed")
        .ok_or("no delivery of A's landing")?;
    let numbers = (
        number_of(&world, &a_code)?,
        number_of(&world, &b_code)?,
        number_of(&world, &a_landing)?,
    );
    ensure!(
        numbers.0 < numbers.1 && numbers.1 < numbers.2,
        "A's code, B's code and A's landing in that order: {numbers:?}"
    );
    ensure!(
        world.owing().position(LOCAL_DRIVE, "boomdrive").is_none(),
        "a position"
    );
    let answer = world.engine().inbox("boomdrive", Some(&a), true);
    let landed = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    ensure_eq!(
        collected(&answer)?,
        vec![
            "fix--a code delivered".to_string(),
            format!("fix--a submission landed {landed}"),
        ],
        "what boomdrive's inbox naming A collected"
    );
    ensure!(
        matches!(&answer, Answer::Inbox { left_owed, .. } if *left_owed == vec![a_landing.clone()]),
        "A's landing named left owed: {answer:?}"
    );
    let owing = world.owing();
    ensure_eq!(
        owing
            .position(LOCAL_DRIVE, "boomdrive")
            .map(|position| position.number),
        Some(numbers.0),
        "boomdrive's position, at A's code end"
    );
    for key in [&b_code, &a_landing] {
        ensure!(
            owing.deliveries.get(key).is_some_and(|delivery| delivery
                .owed
                .iter()
                .any(|owed| owed.recipient == "boomdrive")),
            "{key} owed to boomdrive"
        );
    }
    Ok(())
}

/// Every owed delivery given: a message owed to `east/planner` in the store
/// of the host, past its position there, and, after a delivery to another,
/// an end owed to it in the store of `local`; its inbox with `--confirm`
/// naming no place gives both, names none left owed, and its position in
/// each store stands at the number of what it confirmed there
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
/// a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host).
fn every_owed_delivery_given(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream("east", Some(Stream::default()));
    world.host.set_standing(
        "east/planner",
        Some(StandingAgent {
            source: "acme".into(),
            agent: "east-planner".into(),
            session: Some("east".into()),
            answers: None,
            answerer: false,
        }),
    );
    let message = |words: &str| match world.engine.message_address(
        "east/planner",
        words,
        &flume_core::Answering::default(),
    ) {
        Answer::Messaged { key, .. } => Ok(key),
        other => Err(format!("the message answered {other:?}")),
    };
    let mut before = vec![];
    for words in ["one", "two", "three"] {
        before.push(message(words)?);
    }
    world
        .engine()
        .confirm("east/planner", std::slice::from_ref(&before[2]));
    let fourth = message("four")?;
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    let other = fix_with(&world, "other", &["boomdrive"])?;
    deliver_fix(&world, &other);
    world.settle(&other);
    let theirs = fix_with(&world, "theirs", &["east/planner"])?;
    deliver_fix(&world, &theirs);
    world.settle(&theirs);
    let end = world
        .delivery_key("fix--theirs", "stage/code/1/delivered")
        .ok_or("no delivery of the end")?;
    // Each store numbers each event among every event it took, so the
    // numbers skip; the fourth message lies past the position in the
    // store of the host, and the end after the other's delivery in the
    // store of local (a-reader-keeps-its-own-position).
    let third = number_of(&world, &before[2])?;
    let between = world
        .delivery_key("fix--other", "stage/code/1/delivered")
        .ok_or("no delivery of the other's end")?;
    let numbers = (
        number_of(&world, &fourth)?,
        number_of(&world, &between)?,
        number_of(&world, &end)?,
    );
    ensure!(
        third < numbers.0 && numbers.1 < numbers.2,
        "the third message's number {third}, and the fourth's, the other's and the end's: {numbers:?}"
    );
    let owing = world.owing();
    ensure_eq!(
        (
            owing.deliveries.get(&fourth).map(|d| d.drive.as_str()),
            owing.deliveries.get(&end).map(|d| d.drive.as_str())
        ),
        (Some(HOST_STORE), Some(LOCAL_DRIVE)),
        "the stores of the message and the end"
    );
    ensure_eq!(
        (
            owing
                .position(HOST_STORE, "east/planner")
                .map(|position| position.number),
            owing.position(LOCAL_DRIVE, "east/planner")
        ),
        (Some(third), None),
        "the positions before"
    );
    let answer = world.engine().inbox("east/planner", None, true);
    let Answer::Inbox {
        ends,
        messages,
        left_owed,
        ..
    } = &answer
    else {
        return Err(format!("the inbox answered {answer:?}"));
    };
    ensure_eq!(
        (
            ends.iter()
                .map(|collected| collected.end.delivery.clone())
                .collect::<Vec<_>>(),
            messages
                .iter()
                .map(|message| message.key.clone())
                .collect::<Vec<_>>()
        ),
        (vec![Some(end)], vec![fourth]),
        "what the inbox gave"
    );
    ensure!(left_owed.is_empty(), "left owed: {left_owed:?}");
    let owing = world.owing();
    ensure_eq!(
        (
            owing
                .position(HOST_STORE, "east/planner")
                .map(|position| position.number),
            owing
                .position(LOCAL_DRIVE, "east/planner")
                .map(|position| position.number)
        ),
        (Some(numbers.0), Some(numbers.2)),
        "the positions after"
    );
    Ok(())
}

/// A wait behind an owed end: fix A's code end owed to `ops` and not given,
/// and `ops` waits on fix B's submission with `--confirm`; the wait answers
/// with B's landing, `ops`'s position stays none, and the answer names the
/// landing left owed
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn a_wait_behind_an_owed_end(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold, Plan::Land]);
    let a = fix_for_ops(&world, "a")?;
    deliver_fix(&world, &a);
    world.settle(&a);
    let b = fix_for_ops(&world, "b")?;
    deliver_fix(&world, &b);
    world.settle(&b);
    let a_code = world
        .delivery_key("fix--a", "stage/code/1/delivered")
        .ok_or("no delivery of A's code")?;
    let landing = world
        .delivery_key("fix--b", "submission/1/landed")
        .ok_or("no delivery of B's landing")?;
    ensure!(
        number_of(&world, &a_code)? < number_of(&world, &landing)?,
        "A's code end before B's landing"
    );
    let answer = world
        .engine()
        .wait(&b, &WaitFor::Submission, "ops", Some(10), true);
    let (end, delivered) = waited(&answer)?.ok_or("still waiting")?;
    ensure!(
        delivered && end.delivery.as_deref() == Some(landing.as_str()),
        "the wait's answer: {answer:?}"
    );
    ensure!(
        matches!(&answer, Answer::Waited { left_owed, .. } if *left_owed == vec![landing.clone()]),
        "the landing named left owed: {answer:?}"
    );
    ensure!(
        world.owing().position(LOCAL_DRIVE, "ops").is_none(),
        "ops's position: {:?}",
        world.owing().position(LOCAL_DRIVE, "ops")
    );
    Ok(())
}

/// An inbox naming a place under which no document stands is refused naming
/// it, and marks nothing delivered.
fn a_name_under_which_nothing_stands(_: &()) -> Outcome {
    let world = World::new();
    let one = landed_with(&world, "one", &["ops", "boomdrive"])?;
    let before = tidied(&world);
    let nothing = World::id("fix", "nothing");
    let reason = refused(&world.engine().inbox("boomdrive", Some(&nothing), true))?;
    ensure!(
        reason.contains(&nothing.0),
        "the refusal names no place: {reason}"
    );
    ensure_eq!(tidied(&world), before, "the documents after the refusal");
    ensure_eq!(
        end_keyed(&world, &one, "submission/1/landed")?.pending_for,
        vec!["ops".to_string(), "boomdrive".to_string()],
        "whom the landing waits on"
    );
    Ok(())
}

/// Whether `token` is eight hex characters, as a launch takes one.
fn a_token(token: &str) -> bool {
    token.len() == 8 && token.chars().all(|char| char.is_ascii_hexdigit())
}

/// The delivery a store holds under `key`, as recorded.
fn delivery_under(world: &World, key: &str) -> Option<weir_delivery::Delivery> {
    world
        .deliveries()
        .into_iter()
        .find_map(|record| match record {
            weir_delivery::Event::Delivery(delivery) if delivery.key().as_str() == key => {
                Some(delivery)
            }
            _ => None,
        })
}

/// The readers weir's `pending` gives the delivery under `key` owed to, now
/// by the fake host's clock
/// (the-delivery-calls-are-functions-over-records-and-times).
fn owed_to(world: &World, key: &str) -> Result<Vec<String>, String> {
    let now = flume_core::deliveries::time(world.host.now());
    let mut owed_to = vec![];
    for (_, events) in world.numbered() {
        let owed = weir_delivery::pending(&events, &now).map_err(|why| why.to_string())?;
        owed_to.extend(
            owed.readers
                .iter()
                .filter(|reader| {
                    reader
                        .deliveries
                        .iter()
                        .any(|owed| owed.delivery.key().as_str() == key)
                })
                .map(|reader| reader.reader.to_string()),
        );
    }
    Ok(owed_to)
}

/// A place launched twice: two launches of one place never share a
/// delivery's key (a-delivery-is-recorded-once-per-key-and-never-changes).
fn a_place_launched_twice(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = fix_for_ops(&world, "twice")?;
    let first = world
        .held(&id)
        .and_then(|held| held.place.token)
        .ok_or("the first launch took no token")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    world.confirm_every("ops");
    world.engine().settle(None);
    ensure!(
        world.held(&id).is_none() && tidied(&world).is_empty(),
        "the first place, landed with nothing pending, stands"
    );
    let first_key = format!("fix--twice/{first}/stage/code/1/delivered");
    ensure!(
        delivery_under(&world, &first_key).is_some(),
        "no delivery recorded under {first_key}"
    );
    world.terminal.remove_session("ops");
    let id = fix_for_ops(&world, "twice")?;
    let second = world
        .held(&id)
        .and_then(|held| held.place.token)
        .ok_or("the second launch took no token")?;
    ensure!(
        a_token(&first) && a_token(&second) && first != second,
        "the two launches' tokens: {first} and {second}"
    );
    deliver_fix(&world, &id);
    world.settle(&id);
    let second_key = format!("fix--twice/{second}/stage/code/1/delivered");
    let delivery = delivery_under(&world, &second_key)
        .ok_or(format!("no delivery recorded under {second_key}"))?;
    ensure_eq!(
        delivery
            .readers()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        vec!["ops".to_string()],
        "the second delivery's readers"
    );
    ensure_eq!(
        owed_to(&world, &second_key)?,
        vec!["ops".to_string()],
        "whom the second delivery is owed to"
    );
    Ok(())
}

/// The fix `one` for `ops`, its submission held, its code delivered and
/// handed to `ops` by one notice.
fn handed_to_ops(world: &World) -> Result<PlaceId, String> {
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(world, "one")?;
    deliver_fix(world, &id);
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices to ops");
    Ok(id)
}

/// Handed and stopped before acting: a code end handed to `ops` by notice,
/// `ops` cleared before it confirms it, stays pending for `ops`, since a
/// hand-over confirms nothing. No second notice goes at later settles, and
/// `ops`'s next inbox gives it
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn handed_and_stopped_before_acting(_: &()) -> Outcome {
    let world = World::new();
    let id = handed_to_ops(&world)?;
    world.terminal.remove_session("ops");
    world.terminal.add_session("ops", AgentState::Waiting);
    for _ in 0..3 {
        world.host.advance(60);
        world.settle(&id);
    }
    ensure_eq!(
        world.terminal.notices("ops").len(),
        1,
        "notices to ops after it was cleared"
    );
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(
        deliveries(&end),
        vec![("ops".to_string(), DeliveredBy::Notice)],
        "code's hand-overs"
    );
    ensure_eq!(end.pending_for, vec!["ops".to_string()], "pending for");
    ensure_eq!(
        collected(&world.engine().inbox("ops", None, false))?,
        vec!["fix--one code delivered".to_string()],
        "what ops's next inbox gave"
    );
    Ok(())
}

/// A notice claimed and not recorded: a notice answered sent whose
/// hand-over the store of its drive refused three times is sent no second
/// time: its record alone is tried again, each time after a longer wait, and
/// stands at the claim's time once the store takes it.
fn a_notice_claimed_and_not_recorded(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a question"
    );
    world.terminal.set_session_state("ops", AgentState::Waiting);
    // The claim is taken at flume host before the send; while the send is
    // in flight the store comes to refuse the hand-over's commit, so the
    // claim is marked answered.
    let drive = world.drive.clone();
    world.terminal.during_next_send(move || {
        drive.refuse_holding("v4.Handover", Some("the store is shut"));
    });
    world.host.advance(30);
    let claimed_at = world.host.now();
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices sent");
    ensure!(
        world
            .drive
            .commits()
            .iter()
            .any(|(events, taken)| !taken && events.iter().any(|event| event.name() == HANDOVER)),
        "the hand-over's commit was not refused"
    );
    ensure!(
        world
            .claims
            .log
            .calls()
            .iter()
            .any(|call| call.starts_with("answered")),
        "the claim was not marked answered"
    );
    let refused = || {
        let commits = world.drive.commits();
        let holds = |events: &Vec<Event>| events.iter().any(|event| event.name() == HANDOVER);
        let refused = commits
            .iter()
            .filter(|(events, taken)| !taken && holds(events));
        refused.count()
    };
    // Tried again after 10 seconds and then after 20, and not between.
    for (seconds, tried) in [(5, 1), (10, 2), (15, 2), (10, 3), (30, 3)] {
        world.host.advance(seconds);
        world.settle(&id);
        ensure_eq!(refused(), tried, "the tries of the record");
        ensure_eq!(world.terminal.notices("ops").len(), 1, "notices sent again");
    }
    world.drive.refuse_holding("v4.Handover", None);
    world.host.advance(30);
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices sent again");
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(
        end.deliveries
            .iter()
            .map(|delivery| (delivery.recipient.as_str(), delivery.at, delivery.by))
            .collect::<Vec<_>>(),
        vec![("ops", claimed_at, DeliveredBy::Notice)],
        "the hand-over recorded at the claim's time"
    );
    Ok(())
}

/// A notice's hand-over met by another settle's record of its claim, as two
/// settles at once meet on a host: the one sending it records it on the
/// terminal's answer, the other read the claim once the terminal answered
/// it sent, before the sender's record.
fn a_notice_recorded_by_two_settles(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a question"
    );
    world.terminal.set_session_state("ops", AgentState::Waiting);
    // The settle's first commit is the sent notice's hand-over; another
    // settle runs just before it, reading the claim still sending, with no
    // hand-over recorded.
    let engine = world.engine();
    let other = id.clone();
    world
        .drive
        .before_next_commit(move || drop(engine.settle(Some(&other))));
    world.host.advance(30);
    let claimed_at = world.host.now();
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices sent");
    world.host.advance(30);
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices sent again");
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(
        end.deliveries
            .iter()
            .map(|delivery| (delivery.recipient.as_str(), delivery.at, delivery.by))
            .collect::<Vec<_>>(),
        vec![("ops", claimed_at, DeliveredBy::Notice)],
        "the hand-over recorded once at the claim's time"
    );
    Ok(())
}

/// A notice's send refused while another settle reads its claim, as a
/// terminal's call fails under a host's load while a caller's watch
/// settles: the other settle records no hand-over of a notice the terminal
/// never typed, the claim is taken back, and the settle's own later
/// delivery sends the notice, its one hand-over recorded by that send.
fn a_notice_refused_while_another_settle_reads_its_claim(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a question"
    );
    world.terminal.set_session_state("ops", AgentState::Waiting);
    // The settle's first send is refused, nothing typed, and another
    // settle runs while it is in flight, reading the claim with no
    // hand-over recorded.
    let engine = world.engine();
    let other = id.clone();
    let ran = Arc::new(Mutex::new(false));
    let other_ran = ran.clone();
    world
        .terminal
        .refuse_next_send("the terminal did not answer within its bound", move || {
            drop(engine.settle(Some(&other)));
            *other_ran
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = true;
        });
    world.host.advance(30);
    let sent_at = world.host.now();
    world.settle(&id);
    ensure!(
        *ran.lock().unwrap_or_else(|poisoned| poisoned.into_inner()),
        "the other settle did not run while the send was in flight"
    );
    ensure_eq!(
        world.terminal.notices("ops").len(),
        1,
        "notices sent once the refused send's claim was taken back"
    );
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(
        end.deliveries
            .iter()
            .map(|delivery| (delivery.recipient.as_str(), delivery.at, delivery.by))
            .collect::<Vec<_>>(),
        vec![("ops", sent_at, DeliveredBy::Notice)],
        "the hand-over recorded once, by the notice sent"
    );
    ensure!(
        flume_seams::Claims::read(&*world.claims)?.is_empty(),
        "a claim left standing"
    );
    world.host.advance(30);
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices sent again");
    Ok(())
}

/// An inbox met by a settle's notice, as a role's run collects its end
/// while a caller's watch settles: the inbox hands the end over after the
/// settle read it handed to no one and before it claims the notice.
fn an_inbox_before_the_notices_claim(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent into a question"
    );
    // A caller keeps watch, so the inbox settles nothing itself.
    world.engine.settle_every(3600);
    world.terminal.set_session_state("ops", AgentState::Waiting);
    // ops's inbox runs just before the settle's claim.
    let collected_by = Arc::new(Mutex::new(None));
    let engine = world.engine();
    let into = collected_by.clone();
    world.claims.before_next_claim(move || {
        let answer = engine.inbox("ops", None, false);
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(answer);
    });
    world.host.advance(30);
    world.settle(&id);
    let answer = collected_by
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or("the inbox did not run")?;
    ensure_eq!(
        collected(&answer)?,
        vec!["fix--one code delivered".to_string()],
        "what ops's inbox gave"
    );
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent after the inbox handed the end: {:?}",
        world.terminal.notices("ops")
    );
    world.host.advance(30);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice sent at the next settle"
    );
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(
        deliveries(&end),
        vec![("ops".to_string(), DeliveredBy::Inbox)],
        "code's hand-overs"
    );
    ensure!(
        flume_seams::Claims::read(&*world.claims)?.is_empty(),
        "a claim left standing"
    );
    Ok(())
}

/// How many commits the stores of the world's drives took, so a call that
/// commits nothing leaves it as it was.
fn deliveries_version(world: &World) -> usize {
    world
        .drives
        .open_stores()
        .iter()
        .map(|(_, store)| store.taken().len())
        .sum()
}

/// Confirmed twice: `ops` confirming a code end's delivery key twice moves
/// its position to the end's number, with when, the end delivered to `ops`,
/// and the second confirm writes nothing and gives the position unmoved and
/// when it moved there
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn confirmed_twice(_: &()) -> Outcome {
    let world = World::new();
    let id = handed_to_ops(&world)?;
    let key = world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery of code")?;
    let number = world
        .owing()
        .deliveries
        .get(&key)
        .map(|delivery| delivery.number)
        .ok_or("no number of code's delivery")?;
    world.host.advance(60);
    let first_at = world.host.now();
    let position = Some(Position {
        drive: LOCAL_DRIVE.into(),
        number,
        key: key.clone(),
        at: first_at,
    });
    let first = world.engine().confirm("ops", std::slice::from_ref(&key));
    ensure_eq!(
        first,
        Answer::Confirmed {
            recipient: "ops".into(),
            confirmed: vec![flume_core::KeyConfirmed {
                key: key.clone(),
                at: first_at,
                moved: true,
                before: false,
            }],
            position: position.clone(),
        },
        "the first confirmation, ops's position at the end's number"
    );
    ensure_eq!(first.exit(), 0, "the first's exit");
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure!(
        end.pending_for.is_empty(),
        "code pending once ops confirmed it"
    );
    ensure!(
        end.confirmed
            .iter()
            .any(|confirmed| confirmed.recipient == "ops" && confirmed.at == first_at),
        "code delivered to ops: {:?}",
        end.confirmed
    );
    let version = deliveries_version(&world);
    world.host.advance(60);
    let second = world.engine().confirm("ops", std::slice::from_ref(&key));
    ensure_eq!(
        second,
        Answer::Confirmed {
            recipient: "ops".into(),
            confirmed: vec![flume_core::KeyConfirmed {
                key,
                at: first_at,
                moved: false,
                before: true,
            }],
            position,
        },
        "the second confirmation, the position unmoved"
    );
    ensure_eq!(
        deliveries_version(&world),
        version,
        "the deliveries written by the second"
    );
    Ok(())
}

/// A later key delivers the earlier: two ends owed to `ops`, after a
/// delivery to another recipient, and `ops` confirms the later's key; both
/// read delivered to `ops` and its position stands at the later's number
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn a_later_key_delivers_the_earlier(_: &()) -> Outcome {
    let world = World::new();
    landed_with(&world, "theirs", &["boomdrive"])?;
    landed_away(&world, "one")?;
    let code = world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery of code")?;
    let landing = world
        .delivery_key("fix--one", "submission/1/landed")
        .ok_or("no delivery of the landing")?;
    let number = |key: &str| {
        world
            .owing()
            .deliveries
            .get(key)
            .map(|delivery| delivery.number)
            .ok_or(format!("no number of {key}"))
    };
    let (earlier, later) = (number(&code)?, number(&landing)?);
    ensure!(
        1 < earlier && earlier < later,
        "the ends' numbers, {earlier} and {later}, after boomdrive's"
    );
    let answer = world
        .engine()
        .confirm("ops", std::slice::from_ref(&landing));
    ensure!(
        matches!(&answer, Answer::Confirmed { position: Some(position), .. }
            if position.number == later && position.key == landing),
        "ops's position once it confirmed the later key: {answer:?}"
    );
    let owing = world.owing();
    for key in [&code, &landing] {
        let delivery = owing
            .deliveries
            .get(key)
            .ok_or(format!("{key} let go of"))?;
        ensure!(
            delivery
                .confirmed
                .iter()
                .any(|confirmed| confirmed.recipient == "ops"),
            "{key} delivered to ops: {:?}",
            delivery.confirmed
        );
        ensure!(
            !delivery.owed.iter().any(|owed| owed.recipient == "ops"),
            "{key} still owed to ops: {:?}",
            delivery.owed
        );
    }
    ensure_eq!(
        owing
            .position(LOCAL_DRIVE, "ops")
            .map(|position| position.number),
        Some(later),
        "ops's position"
    );
    Ok(())
}

/// A recipient that is a reader with storage of its own: a fix for `ops`
/// and `runner` delivers its code end while both wait in their panes. One
/// notice goes to `ops` and none to `runner`, the end's delivery names
/// both, and no hand-over to `runner` is recorded
/// (a-reader-keeps-its-own-position).
fn a_recipient_that_is_a_reader_with_storage(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_readers_with_storage(&["runner"]);
    world.terminal.add_session("ops", AgentState::Waiting);
    world.terminal.add_session("runner", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_with(&world, "one", &["ops", "runner"])?;
    deliver_fix(&world, &id);
    world.settle(&id);
    world.engine().settle(None);
    ensure_eq!(world.terminal.notices("ops").len(), 1, "the notices to ops");
    ensure!(
        world.terminal.notices("runner").is_empty(),
        "a notice to runner: {:?}",
        world.terminal.notices("runner")
    );
    let key = world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery of code")?;
    let owing = world.owing();
    let delivery = owing.deliveries.get(&key).ok_or("no delivery")?;
    ensure_eq!(
        delivery.readers,
        vec!["ops".to_string(), "runner".to_string()],
        "the delivery's readers"
    );
    ensure!(
        !delivery
            .handovers
            .iter()
            .any(|handover| handover.recipient == "runner"),
        "a hand-over to runner: {:?}",
        delivery.handovers
    );
    ensure_eq!(
        delivery.own,
        vec!["runner".to_string()],
        "the readers with storage"
    );
    Ok(())
}

/// A reader with storage alone: a fix for `runner` alone lands, no notice
/// is sent, the tidy keeps no held state of the place, and the host's
/// deliveries keep the landing's delivery
/// (a-reader-keeps-its-own-position).
fn a_reader_with_storage_alone(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_readers_with_storage(&["runner"]);
    world.terminal.add_session("runner", AgentState::Waiting);
    let id = landed_with(&world, "one", &["runner"])?;
    world.engine().settle(None);
    world.engine().tidy(None);
    ensure!(
        world.terminal.every_notice().is_empty(),
        "a notice sent: {:?}",
        world.terminal.every_notice()
    );
    ensure!(world.held(&id).is_none(), "the place's own document");
    ensure!(tidied(&world).is_empty(), "a document kept for runner");
    let landing = world
        .deliveries()
        .into_iter()
        .find_map(|record| match record {
            weir_delivery::Event::Delivery(delivery)
                if delivery.key().as_str().ends_with("/submission/1/landed") =>
            {
                Some(delivery)
            }
            _ => None,
        });
    ensure!(landing.is_some(), "the landing's delivery let go of");
    Ok(())
}

/// A confirm refused: `flume confirm` as `runner`, a reader with storage of
/// its own, of a key naming it is refused naming `runner` and `--after`,
/// nothing written (a-reader-keeps-its-own-position).
fn a_confirm_by_a_reader_with_storage_refused(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_readers_with_storage(&["runner"]);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_with(&world, "one", &["ops", "runner"])?;
    deliver_fix(&world, &id);
    world.settle(&id);
    let key = world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery of code")?;
    let version = deliveries_version(&world);
    let answer = world.engine().confirm("runner", std::slice::from_ref(&key));
    let reason = refused(&answer)?;
    ensure!(
        reason.contains("runner") && reason.contains("--after"),
        "the refusal: {reason}"
    );
    ensure_eq!(answer.exit(), 1, "the refusal's exit");
    ensure_eq!(
        deliveries_version(&world),
        version,
        "the deliveries written by the refusal"
    );
    ensure!(
        world.owing().position(LOCAL_DRIVE, "runner").is_none(),
        "runner's position"
    );
    Ok(())
}

/// Status of an end for a reader with storage: past the host's span, status
/// of a place whose code end names `ops` and `runner` gives the end expired
/// for `ops`, and `runner` keeping its own position, which the host's
/// expired does not list (a-reader-keeps-its-own-position).
fn status_of_an_end_for_a_reader_with_storage(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_readers_with_storage(&["runner"]);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_with(&world, "one", &["ops", "runner"])?;
    deliver_fix(&world, &id);
    world.settle(&id);
    world.host.advance(ENDS_EXPIRE);
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(
        end.owed,
        vec![OwedTo {
            noticed_at: None,
            recipient: "ops".into(),
            expired: true,
            known: false,
        }],
        "whom code's end is owed to"
    );
    ensure_eq!(
        end.own,
        vec!["runner".to_string()],
        "keeping its own position"
    );
    ensure_eq!(end.pending_for, vec!["ops".to_string()], "pending for");
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("the host's status was refused".into());
    };
    ensure!(
        host.expired.iter().all(|end| end.recipient != "runner"),
        "runner listed expired: {:?}",
        host.expired
    );
    ensure!(
        host.expired
            .iter()
            .any(|end| end.recipient == "ops" && end.key.to_string() == "stage/code/1/delivered"),
        "ops's expired end not listed: {:?}",
        host.expired
    );
    Ok(())
}

/// What a read past a position gave: each delivery's number and key, and
/// the feed's last number.
fn read_after(answer: &Answer) -> Result<(Vec<(u64, String)>, u64), String> {
    match answer {
        Answer::ReadAfter {
            deliveries, last, ..
        } => Ok((
            deliveries
                .iter()
                .map(|delivery| (delivery.number, delivery.key.clone()))
                .collect(),
            *last,
        )),
        other => Err(format!("the read answered {other:?}")),
    }
}

/// Read twice: `runner`, a reader with storage of its own, reads after 0
/// and then after 3, and each read gives the deliveries naming it past that
/// number, with the last number; the store holds no hand-over
/// and no position of `runner` (a-reader-keeps-its-own-position).
fn read_twice(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_readers_with_storage(&["runner"]);
    world
        .queue
        .plan_submits(vec![Plan::Land, Plan::Hold, Plan::Hold]);
    landed_with(&world, "one", &["runner"])?;
    let two = fix_with(&world, "two", &["runner"])?;
    deliver_fix(&world, &two);
    world.settle(&two);
    let key = |short: &str, end: &str| {
        world
            .delivery_key(short, end)
            .ok_or(format!("no delivery of {short} [{end}]"))
    };
    // The store numbers each event among every event it took, so each
    // delivery's number is the store's.
    let numbered =
        |key: String| -> Result<(u64, String), String> { Ok((number_of(&world, &key)?, key)) };
    let three = vec![
        numbered(key("fix--one", "stage/code/1/delivered")?)?,
        numbered(key("fix--one", "submission/1/landed")?)?,
        numbered(key("fix--two", "stage/code/1/delivered")?)?,
    ];
    let version = deliveries_version(&world);
    let (first, last) = read_after(&world.engine().read_after("runner", None, 0))?;
    ensure_eq!(first, three, "the first read");
    ensure!(last >= three[2].0, "the first read's last number {last}");
    ensure_eq!(
        deliveries_version(&world),
        version,
        "the deliveries written by a read"
    );
    let theirs = fix_with(&world, "theirs", &["ops"])?;
    deliver_fix(&world, &theirs);
    world.settle(&theirs);
    world.queue.decide(REPOSITORY, "fix/two", Plan::Land);
    world.settle(&two);
    let theirs = number_of(&world, &key("fix--theirs", "stage/code/1/delivered")?)?;
    let landing = numbered(key("fix--two", "submission/1/landed")?)?;
    ensure!(
        last < theirs && theirs < landing.0,
        "the delivery to another reader, {theirs}, between {last} and {}",
        landing.0
    );
    let second = landing.0;
    ensure_eq!(
        read_after(&world.engine().read_after("runner", None, last))?,
        (vec![landing], second),
        "the second read"
    );
    let records = world.deliveries();
    ensure!(
        !records.iter().any(|record| matches!(record,
            weir_delivery::Event::Handover(handover) if handover.reader.as_str() == "runner")),
        "a hand-over to runner"
    );
    ensure!(
        world.owing().position(LOCAL_DRIVE, "runner").is_none(),
        "runner's position"
    );
    Ok(())
}

/// An end whose place is gone: `runner` reading past an end whose place's
/// documents were removed is given the end's key, number and message as its
/// delivery recorded them
/// (a-delivery-is-recorded-once-per-key-and-never-changes).
fn an_end_whose_place_is_gone(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_readers_with_storage(&["runner"]);
    let id = landed_with(&world, "one", &["runner"])?;
    world.engine().settle(None);
    ensure!(
        world.held(&id).is_none() && tidied(&world).is_empty(),
        "a held state of the place stands"
    );
    let landing = world
        .delivery_key("fix--one", "submission/1/landed")
        .ok_or("no delivery of the landing")?;
    let recorded = delivery_under(&world, &landing).ok_or("the landing's delivery")?;
    let number = world
        .owing()
        .deliveries
        .get(&landing)
        .map(|delivery| delivery.number)
        .ok_or("no number of the landing")?;
    let answer = world.engine().read_after("runner", None, 0);
    let Answer::ReadAfter { deliveries, .. } = &answer else {
        return Err(format!("the read answered {answer:?}"));
    };
    let read = deliveries
        .iter()
        .find(|delivery| delivery.key == landing)
        .ok_or(format!("the landing not read: {answer:?}"))?;
    ensure_eq!(
        (read.number, read.message.as_str(), read.end.is_none()),
        (number, recorded.message().as_str(), true),
        "the landing as its delivery recorded it"
    );
    Ok(())
}

/// A delivery that names a reader with storage: a fix for `ops` and
/// `runner` lands and `ops` confirms its landing. Once the place is settled
/// and tidied its documents are removed, both deliveries stay in the host's
/// deliveries, and a read by `runner` after 0 gives both
/// (a-reader-keeps-its-own-position).
fn a_delivery_that_names_a_reader_with_storage(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_readers_with_storage(&["runner"]);
    let id = landed_with(&world, "one", &["ops", "runner"])?;
    world.confirm("ops", "fix--one", &["submission/1/landed"])?;
    world.engine().settle(None);
    world.engine().tidy(None);
    ensure!(
        world.held(&id).is_none() && tidied(&world).is_empty(),
        "a held state of the place stands"
    );
    let keys: Vec<String> = ["stage/code/1/delivered", "submission/1/landed"]
        .iter()
        .map(|end| world.delivery_key("fix--one", end))
        .collect::<Option<_>>()
        .ok_or("a delivery let go of")?;
    ensure!(
        logged(&world, "let go of the delivery").is_empty(),
        "the log: {:?}",
        logged(&world, "let go of the delivery")
    );
    let (read, _) = read_after(&world.engine().read_after("runner", None, 0))?;
    ensure_eq!(
        read.into_iter().map(|(_, key)| key).collect::<Vec<_>>(),
        keys,
        "what runner reads after 0"
    );
    Ok(())
}

/// A key of another recipient's: `ops` confirming a key of `boomdrive`'s
/// end is refused naming the key and reader, and a key no end is under is
/// refused naming the key, nothing written
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn a_key_of_another_recipients(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let mut launch = launch("fix", "theirs", Some("mend it"));
    launch.recipients = vec!["boomdrive".into()];
    launched(&world.engine.launch(&launch))?;
    let id = World::id("fix", "theirs");
    world.settle(&id);
    deliver_fix(&world, &id);
    world.settle(&id);
    let key = world
        .delivery_key("fix--theirs", "stage/code/1/delivered")
        .ok_or("no delivery of code")?;
    let version = deliveries_version(&world);
    let theirs = world.engine().confirm("ops", std::slice::from_ref(&key));
    let reason = refused(&theirs)?;
    ensure!(
        reason.contains(&key) && reason.contains("`reader`"),
        "the refusal of boomdrive's key: {reason}"
    );
    ensure_eq!(theirs.exit(), 1, "the refusal's exit");
    let none = world.engine().confirm("ops", &["no/such/key".to_string()]);
    let reason = refused(&none)?;
    ensure!(
        reason.contains("no/such/key") && reason.contains("`key`"),
        "the refusal of a key no end is under: {reason}"
    );
    ensure_eq!(
        deliveries_version(&world),
        version,
        "the deliveries written by a refusal"
    );
    ensure_eq!(
        end_keyed(&world, &id, "stage/code/1/delivered")?.pending_for,
        vec!["boomdrive".to_string()],
        "code's pending"
    );
    Ok(())
}

/// A fix for the misspelt `bomdrive`, landed and tidied with nothing
/// collected, the fake host's clock a week on and the host settled.
fn misspelt_and_expired(world: &World) -> Result<PlaceId, String> {
    let id = landed_with(world, "one", &["bomdrive"])?;
    world.host.advance(ENDS_EXPIRE);
    world.engine().settle(None);
    Ok(id)
}

/// A misspelt recipient: a fix for the misspelt `bomdrive` lands and
/// nothing collects its ends. A week on, status gives each expired for
/// `bomdrive`, a name never confirmed under, the host lists them, the
/// tidied document stays, and its drop is refused naming `bomdrive`
/// (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known,
/// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
fn a_misspelt_recipient(_: &()) -> Outcome {
    let world = World::new();
    let id = misspelt_and_expired(&world)?;
    let status = world.status(&id)?;
    ensure_eq!(status.ends.len(), 2, "the ends");
    for end in &status.ends {
        ensure_eq!(
            end.owed,
            vec![OwedTo {
                noticed_at: None,
                recipient: "bomdrive".into(),
                expired: true,
                known: false,
            }],
            format!("whom {} is owed to", end.key)
        );
        ensure!(
            end.expires_at.is_some_and(|at| at <= world.host.now()),
            "{}'s expiry: {:?}",
            end.key,
            end.expires_at
        );
    }
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("the host's status was refused".into());
    };
    let mut listed: Vec<(String, String, bool)> = host
        .expired
        .iter()
        .map(|end| (end.key.to_string(), end.recipient.clone(), end.known))
        .collect();
    listed.sort();
    ensure_eq!(
        listed,
        vec![
            (
                "stage/code/1/delivered".to_string(),
                "bomdrive".to_string(),
                false
            ),
            (
                "submission/1/landed".to_string(),
                "bomdrive".to_string(),
                false
            ),
        ],
        "the host's expired ends"
    );
    ensure_eq!(tidied(&world).len(), 1, "the tidied documents");
    let reason = refused(&world.engine().drop_place(&id, false))?;
    ensure!(reason.contains("bomdrive"), "the drop's refusal: {reason}");
    Ok(())
}

/// Confirmed once expired: the operator confirming as `bomdrive` the
/// expired ends' delivery keys delivers them, `bomdrive` reads known, and
/// the next settle removes the document
/// (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
fn confirmed_once_expired(_: &()) -> Outcome {
    let world = World::new();
    let id = misspelt_and_expired(&world)?;
    let keys: Vec<String> = world
        .status(&id)?
        .ends
        .iter()
        .filter_map(|end| end.delivery.clone())
        .collect();
    ensure_eq!(keys.len(), 2, "the delivery keys");
    let answer = world.engine().confirm("bomdrive", &keys);
    ensure!(
        matches!(&answer, Answer::Confirmed { confirmed, .. } if confirmed.len() == 2),
        "the confirmation: {answer:?}"
    );
    ensure!(
        world
            .status(&id)?
            .ends
            .iter()
            .all(|end| end.pending_for.is_empty() && end.confirmed.len() == 1),
        "the ends once confirmed"
    );
    ensure!(
        world.owing().known.contains("bomdrive"),
        "bomdrive not known once it confirmed"
    );
    world.engine().settle(None);
    ensure!(tidied(&world).is_empty(), "the document once delivered");
    ensure!(
        world.owing().known.contains("bomdrive"),
        "bomdrive's name let go of with its deliveries"
    );
    Ok(())
}

/// The lines of flume's log that begin with `start`.
fn logged(world: &World, start: &str) -> Vec<String> {
    world
        .host
        .logged
        .calls()
        .into_iter()
        .filter(|line| line.starts_with(start))
        .collect()
}

/// A delivery not yet recorded: a code end whose delivery the host's
/// deliveries refused to record is given by status pending for `ops` with
/// no delivery key. Once the next settle records it, status names its key,
/// and `ops`'s confirmation of that key is taken.
fn a_delivery_not_yet_recorded(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    world.drive.speak(&every_version_but(DELIVERIES));
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure!(
        world
            .delivery_key("fix--one", "stage/code/1/delivered")
            .is_none(),
        "a delivery recorded in a store that speaks no version of deliveries"
    );
    ensure!(
        world
            .drive
            .commits()
            .iter()
            .all(|(events, taken)| *taken
                && events.iter().all(|event| event.version() != DELIVERIES)),
        "a delivery's event committed or refused: {:?}",
        world.drive.commits()
    );
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(
        end.pending_for,
        vec!["ops".to_string()],
        "pending for, unrecorded"
    );
    ensure_eq!(end.delivery, None, "the key status names, unrecorded");
    ensure_eq!(end.expires_at, None, "the expiry, unrecorded");
    world.drive.speak(VERSIONS);
    world.settle(&id);
    let key = world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery recorded by the next settle")?;
    let end = end_keyed(&world, &id, "stage/code/1/delivered")?;
    ensure_eq!(end.delivery, Some(key.clone()), "the key status names");
    ensure_eq!(
        end.pending_for,
        vec!["ops".to_string()],
        "pending for, recorded"
    );
    let answer = world.engine().confirm("ops", std::slice::from_ref(&key));
    ensure!(
        matches!(&answer, Answer::Confirmed { recipient, confirmed, .. }
            if recipient == "ops" && confirmed.len() == 1 && confirmed[0].key == key),
        "ops's confirmation of the key status named: {answer:?}"
    );
    ensure!(
        end_keyed(&world, &id, "stage/code/1/delivered")?
            .pending_for
            .is_empty(),
        "code's end once ops confirmed it"
    );
    Ok(())
}

/// Kept until each recipient confirms: a fix for `ops` and `boomdrive`
/// lands, both confirm its code end and `ops` its landing. Its tidied
/// document stays owed to `boomdrive` through every settle, and only once
/// `boomdrive`'s position passes the landing does a settle remove the
/// document, the store keeping both deliveries
/// (flume-keeps-only-the-live-state-of-its-places).
fn a_tidied_place_keeps_its_deliveries(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = landed_with(&world, "one", &["ops", "boomdrive"])?;
    let code = "stage/code/1/delivered";
    let landing = "submission/1/landed";
    world.confirm("ops", "fix--one", &[code, landing])?;
    world.confirm("boomdrive", "fix--one", &[code])?;
    let keys: Vec<String> = [code, landing]
        .iter()
        .map(|end| world.delivery_key("fix--one", end))
        .collect::<Option<_>>()
        .ok_or("a delivery not recorded")?;
    let notices = world.terminal.notices("ops").len();
    let kept = |world: &World| -> Outcome {
        ensure_eq!(
            kept_pending_for(world)?,
            vec!["boomdrive".to_string()],
            "whom the tidied document waits on"
        );
        for (end, key) in [code, landing].iter().zip(&keys) {
            ensure_eq!(
                world.delivery_key("fix--one", end),
                Some(key.clone()),
                "the delivery of {end} in the store of its drive"
            );
            ensure_eq!(
                end_keyed(world, &id, end)?.delivery,
                Some(key.clone()),
                "the key status names for {end}"
            );
        }
        let code_end = end_keyed(world, &id, code)?;
        ensure!(
            code_end.pending_for.is_empty()
                && code_end
                    .confirmed
                    .iter()
                    .map(|by| by.recipient.as_str())
                    .eq(["ops", "boomdrive"]),
            "code's end, confirmed by both: {code_end:?}"
        );
        ensure_eq!(
            end_keyed(world, &id, landing)?.pending_for,
            vec!["boomdrive".to_string()],
            "the landing's pending for"
        );
        Ok(())
    };
    world.engine().settle(None);
    kept(&world)?;
    for _ in 0..2 {
        world.host.advance(60);
        world.engine().settle(None);
        world.engine().tidy(None);
        world.engine().inbox("ops", None, false);
        kept(&world)?;
    }
    ensure_eq!(
        world.terminal.notices("ops").len(),
        notices,
        "notices to ops while the document stands"
    );
    world.confirm("boomdrive", "fix--one", &[landing])?;
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "the document once every end was delivered"
    );
    // The store's log keeps both deliveries once the document went
    // (a-prune-keeps-each-readers-position-and-the-logs-last-number).
    ensure!(
        [code, landing]
            .iter()
            .zip(&keys)
            .all(|(end, key)| world.delivery_key("fix--one", end).as_ref() == Some(key)),
        "a delivery gone from the store once its document went"
    );
    Ok(())
}

/// Each delivery logged once: flume's log names each delivery a commit
/// records once its store numbers it, with its key, its drive, its number,
/// its place, its readers and its expiry, once however often the place is
/// settled (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
fn the_log_names_each_delivery(_: &()) -> Outcome {
    let world = World::new();
    let id = landed_away(&world, "one")?;
    let kept = tidied(&world);
    ensure_eq!(kept.len(), 1, "tidied documents");
    let kept_id = kept[0].place.id.clone();
    let mut recorded = vec![];
    let mut keys = vec![];
    for end in ["stage/code/1/delivered", "submission/1/landed"] {
        let key = world
            .delivery_key("fix--one", end)
            .ok_or(format!("no delivery of {end}"))?;
        let status = end_keyed(&world, &id, end)?;
        let expires = status.expires_at.ok_or(format!("no expiry of {end}"))?;
        let number = world
            .owing()
            .deliveries
            .get(&key)
            .map(|delivery| delivery.number)
            .ok_or(format!("no number of {end}"))?;
        recorded.push(format!(
            "recorded the delivery {key}, numbered {number} in the store of the drive local, of \
             {id}, owed to ops, expiring at {}",
            flume_core::deliveries::time(expires)
        ));
        keys.push(key);
    }
    ensure_eq!(
        logged(&world, "recorded the delivery"),
        recorded,
        "the log once the ends were recorded"
    );
    world.host.advance(60);
    world.engine().settle(None);
    world.engine().settle(None);
    ensure_eq!(
        logged(&world, "recorded the delivery"),
        recorded,
        "the log once settled again"
    );
    world.confirm_every("ops");
    world.engine().settle(None);
    ensure!(
        world.held(&kept_id).is_none(),
        "the document once confirmed"
    );
    ensure_eq!(
        logged(&world, "recorded the delivery"),
        recorded,
        "the log once the document went"
    );
    ensure_eq!(keys.len(), 2, "the deliveries logged");
    Ok(())
}

/// The event that tidies a place refused: a fix for `ops` lands while `ops`
/// is away and the store does not take that it is tidied. The place stands
/// with its work gone, status gives its ends pending for `ops`, and the next
/// settle tidies it and keeps it for them
/// (flume-keeps-only-the-live-state-of-its-places).
fn a_tidy_not_written(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    let kept = PlaceId::new(format!("{}@{}", id.0, world.host.now()));
    let tidied = "v10.PlaceCleanedUp";
    world
        .drive
        .refuse_holding(tidied, Some("refused by the test"));
    world.settle(&id);
    ensure!(
        matches!(
            world.held(&kept).map(|held| held.phase),
            Some(Phase::Gone { .. })
        ),
        "the place once its tidy was refused: {:?}",
        world.store.places()
    );
    ensure_eq!(
        logged(&world, "the place "),
        vec![format!(
            "the place {id} was not removed: refused by the test"
        )],
        "the log"
    );
    let keys: Vec<Option<String>> = ["stage/code/1/delivered", "submission/1/landed"]
        .iter()
        .map(|end| world.delivery_key("fix--one", end))
        .collect();
    ensure!(keys.iter().all(Option::is_some), "the deliveries recorded");
    let ends = ends(&world, &kept)?;
    ensure_eq!(
        ends.iter()
            .map(|end| (end.delivery.clone(), end.pending_for.clone()))
            .collect::<Vec<_>>(),
        keys.iter()
            .map(|key| (key.clone(), vec!["ops".to_string()]))
            .collect::<Vec<_>>(),
        "status's ends while the place is not tidied"
    );
    world.drive.refuse_holding(tidied, None);
    world.engine().settle(None);
    ensure!(
        world.held(&id).is_none(),
        "a place at its own path once it was tidied"
    );
    ensure_eq!(
        kept_pending_for(&world)?,
        vec!["ops".to_string()],
        "whom the place kept waits on"
    );
    ensure!(world.held(&kept).is_some(), "the place kept, by its id");
    Ok(())
}
