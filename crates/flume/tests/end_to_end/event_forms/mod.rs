//! Every event that flume's code can write, through the stores that flume
//! host opens (each-event-of-a-place-holds-its-own-facts). A fact that an
//! event's form cannot hold is refused with its whole write, and the place
//! stands still; and a published form is never mended. So this holds each
//! form to what the code can say before it is published.
//!
//! The forms themselves say what is asked of the table of [`cases`]: each
//! field that can be empty is written empty and full, each word of a closed
//! list is said, and each text and each list is written at its largest and
//! one past it. A new event, field or word that no case writes fails the
//! test. What the code never says stands in [`cases::NEVER`], with why.
//!
//! A case is a state that a decision can leave, never an event written by
//! hand: flume's own writer makes the events from it. After each write the
//! place is built from its events alone, as after a restart of flume host,
//! and must be the place that was decided.

mod cases;
mod doors;
mod forms;

use crate::real_stores::RealStores;
use cases::{Case, Step, NEVER};
use flume_core::machine::changes::{differences, unsaid};
use flume_seams::{
    rfc3339_of, DriveStore, HeldState, Host, HostRecords, LeaseFacts, PlaceId, Store, TraceHeld,
};
use forms::{Forms, Says, A_PATH, A_SECRET, A_TOKEN};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use weir_resident::kit::{self, Setup};

thread_local! {
    static NOW: Cell<u64> = const { Cell::new(0) };
    static CASE: Cell<usize> = const { Cell::new(0) };
    static READS: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// How many threads share the cases, each with stores of its own.
const LANES: usize = 16;

/// The time of the write that a case makes.
fn now() -> u64 {
    NOW.get()
}

/// The act of this case writes of the place `id` and not of the one that it is
/// beside.
fn reads(id: String) {
    READS.set(Some(id));
}

/// A name that no other case has.
fn own() -> String {
    format!("case-{}", CASE.get())
}

/// The events that a write made: each one's name without its version, with
/// its arguments.
type Wrote = Vec<(String, Value)>;

fn short(name: &str) -> String {
    name.split_once('.').map_or(name, |(_, name)| name).into()
}

/// The stores of one thread, with what its cases share.
struct Lane {
    real: RealStores,
    template: HeldState,
    /// The place beside which the computer's own documents are written.
    beside: Option<PlaceId>,
    /// The number of the last event of no place.
    last: u64,
}

impl Lane {
    /// Moves the clock on, so each write has a time of its own.
    fn tick(&self) {
        self.real.world.host.advance(10);
        NOW.set(self.real.world.host.now());
    }

    /// The events that the stores hold of the place at `place` since `since`,
    /// and those of no place that they took since the last case.
    fn wrote(&mut self, id: &str, since: u64) -> Wrote {
        let drive = self.real.drive.events_of(id).expect("the drive's events");
        let host = self.real.host.records_of(id).expect("the computer's");
        let own = self.real.host.own_records(self.last).expect("its own");
        self.last = own.last().map_or(self.last, |(number, _)| *number);
        let since = rfc3339_of(since);
        let of_place = drive
            .iter()
            .map(|of| (short(of.name()), of.args()))
            .chain(host.iter().map(|of| (short(of.name()), of.args())))
            .filter(|(_, args)| args["at"].as_str() >= Some(&since));
        let of_none = own.iter().map(|(_, of)| (short(of.name()), of.args()));
        of_place.chain(of_none).collect()
    }

    /// Launches the place that `case` begins with. Or why it is refused.
    fn launched(&self, case: &Case) -> Result<PlaceId, String> {
        self.tick();
        let mut held = self.template.clone();
        cases::named(&mut held, &own());
        (case.base.launch)(&mut held);
        if let Some(set) = &case.launched {
            set(&mut held);
        }
        if let Step::Launch(set) = &case.step {
            set(&mut held);
        }
        let place = held.place.id.clone();
        if let Some(params) = &mut held.place.params {
            let files = &self.real.world.store.files;
            let path = format!("{}/params", files.folder(&place));
            let text = std::mem::replace(params, path);
            files.write_file(&place, params, &text)?;
        }
        self.real.engine().put(&held)?;
        Ok(place)
    }

    /// Runs `case`, and gives the events of its last write. Or why they were
    /// not written, or gave another place back.
    fn run(&mut self, case: &Case) -> Result<Wrote, String> {
        if let Step::Door(shut) = &case.step {
            return match shut {
                Err(why) if !why.is_empty() => Ok(vec![]),
                _ => Err("its door let it in as it is".into()),
            };
        }
        let shares = matches!(&case.step, Step::Act(_)) && case.launched.is_none();
        let place = match self.beside.clone().filter(|_| shares && !case.ends) {
            Some(place) => place,
            None => match self.launched(case) {
                Err(why) if past(case) && at_launch(&why) => return Ok(vec![]),
                launched => launched?,
            },
        };
        if shares && !case.ends {
            self.beside = Some(place.clone());
        }
        let engine = self.real.engine();
        for turn in case.base.turns {
            self.tick();
            let turned = engine.turned(&place, turn);
            turned.map_err(|why| format!("THE CASE'S OWN BASE was refused: {why}"))?;
        }
        let id = self.real.host.registered_at(&place.0)?;
        let id = id.ok_or("the place is not registered")?;
        let mut since = 0;
        if !matches!(case.step, Step::Launch(_)) {
            self.tick();
            since = now();
        }
        match &case.step {
            Step::Launch(_) | Step::Door(_) => {}
            Step::Turn(set) => engine.turned(&place, |held| set(held))?,
            Step::Act(act) => {
                act(&self.real, &place)?;
                let id = READS.take().unwrap_or(id);
                return Ok(self.wrote(&id, since));
            }
        }
        let kept = engine.held(&place).ok_or("the place is gone")?.state;
        let read = self.real.restarted().held(&place);
        let mut read = read
            .ok_or("the place cannot be built from its events")?
            .state;
        unsaid(&kept, &mut read);
        match differences(&read, &kept) {
            differ if differ.is_empty() => Ok(self.wrote(&id, since)),
            differ => Err(format!("its events alone say {}", differ.join(", "))),
        }
    }
}

/// Whether the case's value is one that its form does not hold.
fn past(case: &Case) -> bool {
    matches!(case.says, Says::Past | Says::Shaped(_))
}

/// Whether the launch itself was refused, by an event that it alone writes.
/// Its asker is told so, and no place is left standing still.
fn at_launch(why: &str) -> bool {
    let events = [
        "`v10.PlaceLaunched`",
        "`v10.CheckoutAdded`",
        "`v1.PlaceRegistered`",
        "`v1.CheckoutRegistered`",
    ];
    // The store's own words name the event later.
    let refused = |event: &&str| {
        why.starts_with(*event) || why.contains("refused the commit") && why.contains(*event)
    };
    events.iter().any(refused) || why.contains(" makes of place.")
}

/// `why` cut to what a reader needs of it.
fn brief(why: &str) -> String {
    let mut words = why.replace('\n', " ");
    for letter in ["n", "word "] {
        while words.contains(&letter.repeat(12)) {
            words = words.replace(&letter.repeat(12), &letter.repeat(4));
        }
    }
    words.chars().take(420).collect()
}

/// What the cases of one thread found: the faults, and how often each event
/// was written.
type Found = (Vec<String>, BTreeSet<String>);

/// Runs every case whose number is of the lane `lane`.
fn lane(lane: usize) -> Found {
    let found = Arc::new(Mutex::new(Found::default()));
    let gives = found.clone();
    kit::run(Setup::default(), move |kit| async move {
        let mut lane_of = Lane {
            real: RealStores::open(&kit).await,
            template: cases::template(),
            beside: None,
            last: 0,
        };
        let found = kit.tasks().core(move |_| {
            let forms = Forms::read();
            let mut found = Found::default();
            let every = cases::every(&forms);
            for (n, case) in every.iter().enumerate().filter(|(n, _)| n % LANES == lane) {
                CASE.set(n);
                let wrote = lane_of.run(case);
                found.0.extend(fault(&forms, case, &wrote));
                let names = wrote.into_iter().flatten().map(|(name, _)| name);
                found.1.extend(names);
            }
            found
        });
        *gives.lock().expect("the lane's") = found.await;
    });
    let found = std::mem::take(&mut *found.lock().expect("the lane's"));
    found
}

/// What is wrong with what `case` wrote.
fn fault(forms: &Forms, case: &Case, wrote: &Result<Wrote, String>) -> Option<String> {
    let at = format!("{} {} {}{}", case.event, case.field, case.says, case.what);
    let wrote = match wrote {
        Ok(wrote) => wrote,
        Err(why) => return Some(format!("REFUSED {at}: {}", brief(why))),
    };
    // An amendment's words stay as they were written, a path among them, so
    // each text but one with a secret is kept.
    let written = case.event == "AmendmentKept"
        && ["/amendment/words", "/amendment/change"].contains(&case.field);
    let stays = written && matches!(case.says, Says::Shaped(what) if what != A_SECRET);
    if past(case) && wrote.is_empty() && !stays {
        return None;
    }
    if matches!(case.says, Says::Shaped(_)) {
        let holds = |(_, args): &&(String, Value)| {
            let args = args.to_string();
            args.contains(A_TOKEN) || args.contains(A_PATH) && !written
        };
        if let Some((name, _)) = wrote.iter().find(holds) {
            return Some(format!("HELD BY {name} {at}"));
        }
    }
    let named = |(name, _): &&(String, Value)| name == case.event;
    if wrote
        .iter()
        .filter(named)
        .any(|(_, args)| forms.says(case, args))
    {
        return None;
    }
    let names: Vec<&str> = wrote.iter().map(|(name, _)| &**name).collect();
    let args = wrote.iter().find(named).map(|(_, args)| args.to_string());
    Some(brief(&format!("NOT SAID {at}: {names:?} {args:?}")))
}

#[test]
fn every_event_that_flume_can_write_goes_through_its_store() {
    let lanes: Vec<_> = (0..LANES)
        .map(|n| std::thread::spawn(move || lane(n)))
        .collect();
    let (mut faults, mut written) = Found::default();
    for lane in lanes {
        let found = lane.join().expect("a lane");
        faults.extend(found.0);
        written.extend(found.1);
    }
    faults.sort();
    let forms = Forms::read();
    faults.extend(left_out(&forms, &written));
    assert!(
        faults.is_empty(),
        "{} faults:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

/// Each thing that the forms ask and no case is there for, and each that is
/// written though [`NEVER`] says that it is not.
fn left_out(forms: &Forms, written: &BTreeSet<String>) -> Vec<String> {
    let every = cases::every(forms);
    let of = |case: &Case| {
        (
            case.event.to_string(),
            case.field.to_string(),
            case.says.clone(),
        )
    };
    let there: BTreeSet<_> = every.iter().map(of).collect();
    let mut out = vec![];
    for ask in forms.asks() {
        let (event, field, says) = &ask;
        let done = match says {
            Says::Written => written.contains(event),
            _ => there.contains(&ask),
        };
        let never = NEVER.iter().any(|never| never.is_of(event, field, says));
        if done == never {
            let what = if done {
                "NEVER is wrong of"
            } else {
                "NO CASE is there for"
            };
            out.push(format!("{what} {event} {field} {says}"));
        }
    }
    out
}

/// The two fields that every event of a drive's store has beside its place, its
/// cause and its time, and that can be empty: its launch and the number of its
/// lease.
#[test]
fn each_event_of_a_leased_place_names_its_lease() {
    kit::run(Setup::default(), |kit| async move {
        let real = RealStores::open(&kit).await;
        let events = kit.tasks().core(move |_| {
            let mut held = cases::template();
            cases::named(&mut held, "leased");
            cases::fresh(&mut held);
            let trace = "a".repeat(32);
            held.trace = Some(TraceHeld {
                span: trace[..16].to_string(),
                trace: trace.clone(),
                from: real.world.host.now(),
                ended: None,
            });
            let lease = LeaseFacts {
                launch: "lch-1".into(),
                number: 1,
            };
            held.place.launch_id = Some(lease.launch.clone());
            let writes = cases::writes(&real);
            let launched = cases::joined(&real).launch(&held, Some(&lease), writes);
            launched.expect("the launch");
            let turned = real
                .engine()
                .turned(&held.place.id, |held| held.priority += 1);
            turned.expect("the turn");
            assert!(real.restarted().held(&held.place.id).is_some());
            real.drive.events_of(&trace).expect("the events")
        });
        let events = events.await;
        assert!(events.len() > 2, "{events:?}");
        for event in events {
            let args = event.args();
            assert_eq!(args["launch_id"], "lch-1", "{}", event.name());
            assert_eq!(args["lease_number"], 1, "{}", event.name());
        }
    });
}
