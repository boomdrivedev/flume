//! The queues of a drive's places: weir's, over the drive's store and the
//! computer's own, with flume-core's one function
//! ([`flume_core::machine::queue::Places`]) on them. Each place has its turns
//! one at a time, whoever asks
//! (weir-resident-gives-each-tool-its-queues-and-runs-its-acts,
//! flume-host-decides-each-places-events-in-turn).
//!
//! Whoever asks flume host for something runs the act that its ask begins,
//! and a later ask of it records what became of the act. So a run of an act
//! here waits until its end stands, for as long as the act may take. It waits
//! again where the store shut and opened while flume host ran on. An act
//! of an earlier run of flume host has nobody who waits for it: the queue
//! looks at what it changes ([`Engine::look_at`]) and records what it finds,
//! and the place's next settle reads the rest of what is true
//! (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
//!
//! A turn can say something of this computer alone, such as what a look read
//! of an agent. weir takes no decision of a request that writes to the
//! computer's store and not to the drive's, so [`PlaceTurns`] writes those
//! events itself, in the same turn of the place.

use super::livestore::LiveStoreDrive;
use crate::commands::Build;
use flume_core::machine::queue::{ActCame, Asked, PlaceEvent, Places, Standing, Stored, Turns};
use flume_core::machine::state::OpenAct;
use flume_core::{Engine, HeldStates};
use flume_seams::{host_store, Event};
use livestore_schema::EventInput;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::watch;
use weir_resident::queues::{
    Act, Acts, Checked, Confirm, Decide, Decision, Message, Queues, Records, Running, Step, Stores,
    Tables, Unanswered,
};
use weir_resident::store::Logged;
use weir_resident::tasks::Tasks;

/// flume-core's one function as weir's queues take it.
struct PlaceTurns {
    places: Places,
    build: Build,
}

impl PlaceTurns {
    /// Writes `events`, all that a turn of the place `id` wrote and each for
    /// the computer's own store, with the texts that they name before them.
    /// The turn counts once they stand there. The place's next turn waits
    /// for this one, so it reads them, and the same look then changes
    /// nothing.
    fn write_on_host(&self, id: &str, events: &[PlaceEvent]) -> Result<(), String> {
        let engine = (self.build)()?;
        if let Some(first) = events.first() {
            engine.write_materials(id, &first.materials)?;
        }
        let events: Vec<_> = events
            .iter()
            .filter_map(|event| match &event.event {
                Stored::Host(event) => Some(event.clone()),
                Stored::Drive(_) => None,
            })
            .collect();
        engine.drives_given().host_records().record(&events)
    }
}

impl Decide for PlaceTurns {
    type Thing = String;
    type State = Option<Standing>;
    type Request = Arc<Asked>;
    type Refusal = String;
    type Event = PlaceEvent;
    type Job = OpenAct;
    type Outcome = ActCame;

    fn decide(
        &self,
        id: &String,
        standing: &Option<Standing>,
        message: &Message<Self>,
    ) -> Result<Decision<Self>, String> {
        let asked = matches!(message, Message::Request { .. });
        let message = match message {
            Message::Request { id, request } => Message::Request {
                id: id.clone(),
                request: request.clone(),
            },
            Message::Ended { act, end } => Message::Ended {
                act: act.clone(),
                end: end.clone(),
            },
            Message::Unfinished(act) => Message::Unfinished(act.clone()),
            Message::Stored(event) => Message::Stored(event.clone()),
            Message::News => Message::News,
        };
        let steps = self.places.decide(id, standing, &message)?.into_steps();
        let on_host: Vec<_> = steps
            .iter()
            .filter_map(|step| match step {
                Step::WriteOnHost(event) => Some(event.clone()),
                _ => None,
            })
            .collect();
        if asked && !on_host.is_empty() && on_host.len() == steps.len() {
            self.write_on_host(id, &on_host)?;
            return Ok(Decision::new());
        }
        Ok(steps
            .into_iter()
            .fold(Decision::new(), |decision, step| match step {
                Step::Write(event) => decision.write(event),
                Step::WriteOnHost(event) => decision.write_on_host(event),
                Step::Begin(event, act) => decision.begin(event, act),
                Step::Retry(act) => decision.retry(act),
                Step::Read(act) => decision.read(act),
            }))
    }

    fn unfinished(&self, standing: &Option<Standing>) -> Vec<Act<OpenAct>> {
        self.places.unfinished(standing)
    }
}

/// What reads the places of the drive `drive` for their queues.
struct PlaceRecords {
    drive: String,
    build: Build,
}

/// The id in `args` of what caused an event.
fn cause_in(args: &Value) -> Option<String> {
    args.get("cause")
        .and_then(Value::as_str)
        .map(str::to_string)
}

impl PlaceRecords {
    fn engine(&self) -> Result<Engine, String> {
        (self.build)()
    }

    /// The events of the place `id` in both stores, the computer's first.
    fn events(&self, id: &str) -> Result<Vec<Stored>, String> {
        let drives = self.engine()?.drives_given();
        let host = drives.host_records().records_of(id)?;
        let own = drives.store(&self.drive).events_of(id)?;
        let host = host.into_iter().map(Stored::Host);
        Ok(host.chain(own.into_iter().map(Stored::Drive)).collect())
    }
}

fn args_of(event: &Stored) -> (String, Value) {
    match event {
        Stored::Drive(event) => (event.name().to_string(), event.args()),
        Stored::Host(event) => (event.name().to_string(), event.args()),
    }
}

impl Records<PlaceTurns> for PlaceRecords {
    fn things(&self, _: &Tables) -> Result<Vec<String>, String> {
        self.engine()?.places_of_drive(&self.drive)
    }

    fn state(&self, _: &Tables, id: &String) -> Result<Option<Standing>, String> {
        self.engine()?.standing_of(id)
    }

    /// The texts that the event names are written before it.
    fn event(&self, event: &PlaceEvent) -> Result<EventInput, String> {
        if let Some(place) = event.place() {
            self.engine()?.write_materials(place, &event.materials)?;
        }
        let input = match &event.event {
            Stored::Drive(event) => event.input(),
            Stored::Host(event) => event.input(),
        };
        input.map_err(|refused| refused.to_string())
    }

    fn stored(&self, logged: &Logged) -> Option<(String, PlaceEvent)> {
        let read = Event::read(&logged.name, logged.args.clone())
            .ok()
            .map(Stored::Drive);
        let event = read.or_else(|| {
            let event = host_store::Event::read(&logged.name, logged.args.clone());
            event.ok().map(Stored::Host)
        })?;
        let event = PlaceEvent {
            event,
            cause: cause_in(&logged.args),
            materials: Arc::new([]),
        };
        Some((event.place()?.to_string(), event))
    }

    /// A computer alone serves its places, so no answer and no act of one
    /// waits for the network.
    fn confirm(&self, _: &String) -> Confirm {
        Confirm::OnCommit
    }

    fn applied(&self, _: &Tables, id: &String, events: &[PlaceEvent]) -> Result<bool, String> {
        let held: Vec<_> = self.events(id)?.iter().map(args_of).collect();
        Ok(events
            .iter()
            .all(|event| held.contains(&args_of(&event.event))))
    }

    fn cause(&self, event: &PlaceEvent) -> Option<String> {
        event.cause.clone()
    }

    fn answered(
        &self,
        _: &Tables,
        _: Option<&Tables>,
        id: &String,
        cause: &str,
    ) -> Result<Vec<PlaceEvent>, String> {
        let held = self.events(id)?.into_iter();
        let caused = held.filter(|event| cause_in(&args_of(event).1).as_deref() == Some(cause));
        let caused: Vec<_> = caused
            .map(|event| PlaceEvent {
                event,
                cause: Some(cause.to_string()),
                materials: Arc::new([]),
            })
            .collect();
        let own = caused
            .iter()
            .any(|event| matches!(event.event, Stored::Drive(_)));
        Ok(if own { caused } else { vec![] })
    }
}

/// What waits for the end of each act that this run of flume host began.
struct PlaceActs {
    build: Build,
    states: Arc<HeldStates>,
    /// Moved by each event of a place that stands.
    stood: watch::Receiver<u64>,
}

impl PlaceActs {
    fn open(&self, place: &str, act: &Act<OpenAct>) -> bool {
        // A store that cannot be read shows no end.
        let acts = (self.build)().and_then(|engine| engine.open_acts(place));
        acts.map_or(true, |acts| acts.iter().any(|open| open.id == act.id()))
    }
}

impl Acts<PlaceTurns> for PlaceActs {
    async fn run(&self, place: &String, act: &Act<OpenAct>, _: Running) -> ActCame {
        let mut stood = self.stood.clone();
        loop {
            stood.borrow_and_update();
            if !self.open(place, act) {
                return ActCame::Recorded;
            }
            if stood.changed().await.is_err() {
                return ActCame::NotKnown("flume host stopped".into());
            }
        }
    }

    async fn check(&self, place: &String, act: &Act<OpenAct>, on: Running) -> Checked<ActCame> {
        // Its asker still does it, so its run here waits for its end again.
        if self.states.began(act.id()) {
            return Checked::NotDone;
        }
        let (build, place, job) = (self.build.clone(), place.clone(), act.job().clone());
        let looked = on.tasks().core(move |_| match build() {
            Ok(engine) => engine.look_at(&place, &job),
            Err(why) => ActCame::NotKnown(why),
        });
        match looked.await {
            ActCame::NotKnown(why) => Checked::Unknown(why),
            found => Checked::Happened(found),
        }
    }
}

/// How long the queues of a drive have to end before its store shuts: a turn
/// that has begun ends well within it.
const ENDS_WITHIN: Duration = Duration::from_secs(10);

/// The queues of one drive's places, and the tasks that they run on.
struct Open {
    queues: Queues<PlaceTurns>,
    tasks: Tasks,
}

/// The queues of each drive's places, for as long as its store is open.
#[derive(Default)]
pub struct PlaceQueues {
    drives: Mutex<BTreeMap<String, Open>>,
    runtime: Mutex<Option<Handle>>,
}

impl PlaceQueues {
    /// Opens the queues of the places of `drive` over its open store, on
    /// `tasks`, each event that stands moving `changed`. `build` gives flume
    /// host's cores with none of these queues, since a turn reads the stores
    /// alone.
    pub async fn open(
        &self,
        drive: &str,
        (store, host): (&LiveStoreDrive, &LiveStoreDrive),
        states: Arc<HeldStates>,
        build: Build,
        changed: watch::Sender<u64>,
        tasks: &Tasks,
    ) -> Result<(), String> {
        let (moved, stood) = watch::channel(0u64);
        let tasks = tasks.scope();
        let stores = Stores {
            store: store.opened(),
            host: Some(host.opened()),
        };
        let records = PlaceRecords {
            drive: drive.to_string(),
            build: build.clone(),
        };
        let turns = PlaceTurns {
            places: Places {
                states: states.clone(),
            },
            build: build.clone(),
        };
        let acts = PlaceActs {
            build,
            states,
            stood,
        };
        let queues = Queues::open(stores, turns, records, acts, vec![], &tasks).await?;
        let mut feed = queues.feed();
        tasks.spawn(move |_| async move {
            while feed.next().await.is_some() {
                moved.send_modify(|count| *count += 1);
                changed.send_modify(|count| *count += 1);
            }
        });
        *self.runtime.lock().unwrap_or_else(PoisonError::into_inner) = Some(Handle::current());
        let mut drives = self.drives.lock().unwrap_or_else(PoisonError::into_inner);
        drives.insert(drive.to_string(), Open { queues, tasks });
        Ok(())
    }

    /// Whether any store's queues are open.
    pub fn any(&self) -> bool {
        !self
            .drives
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    }

    /// Ends the queues of `drive`, whose store shuts after them. It waits for
    /// their own tasks alone, for at most [`ENDS_WITHIN`], and for no other of
    /// flume host's.
    pub async fn shut(&self, drive: &str) {
        let open = {
            let mut drives = self.drives.lock().unwrap_or_else(PoisonError::into_inner);
            drives.remove(drive)
        };
        if let Some(open) = open {
            // The store's shut, which follows, ends whatever still runs.
            let _ = open.tasks.stop(ENDS_WITHIN).await;
        }
    }
}

impl Turns for PlaceQueues {
    fn turn(&self, drive: &str, id: &str, cause: &str, asked: Arc<Asked>) -> Result<(), String> {
        let queues = {
            let drives = self.drives.lock().unwrap_or_else(PoisonError::into_inner);
            drives.get(drive).map(|open| open.queues.clone())
        };
        let runtime = self
            .runtime
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let (Some(queues), Some(runtime)) = (queues, runtime) else {
            return Err(format!("the store of the drive {drive} is not open"));
        };
        // weir begins the queue's task as the request is made, before anything
        // waits for its answer, on whatever thread asks.
        let _on = runtime.enter();
        match runtime.block_on(queues.request(id.to_string(), cause, asked)) {
            Ok(_) => Ok(()),
            Err(Unanswered::Refused(why)) => Err(why),
            Err(unanswered) => Err(unanswered.to_string()),
        }
    }

    fn launched(&self, drive: &str, id: &str) {
        let runtime = {
            let runtime = self.runtime.lock();
            runtime.unwrap_or_else(PoisonError::into_inner).clone()
        };
        // The acts run as tasks of the queues' runtime, whatever thread a
        // launch runs on.
        let _on = runtime.as_ref().map(Handle::enter);
        let drives = self.drives.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = drives.get(drive) {
            open.queues.recover(id.to_string());
        }
    }
}
