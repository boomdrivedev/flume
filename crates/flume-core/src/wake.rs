//! Role addresses and the wake. A role's address is `<stream>/<role>`, each
//! part a word of letters, digits, `.`, `_` and `-`: the role a source of
//! the host declares, in the roles file its declaration names, for a stream
//! the host declares; any other recipient's name is a session's. What a
//! source declares for an address is read as its roles file stands at each
//! wake: a run, a standing agent, or the address carried to another host. A
//! run is a place of its source's own kind, launched as the identity
//! `<source>/<kind>` and resolved and locked as a launch's kind is, its
//! version the locks', carrying no declaration of its own; in its
//! repository, on its base (the repository's default branch where it names
//! none), named by its entry's `name`, else `<stream>-<role>`, so two
//! streams' runs of one role are two places; in its address's stream, at
//! its priority, serving its entry's intent, its agents given its entry's
//! settings as a launch's; with its brief where it gives one, the address
//! as its role and as its agents' session name, and no recipient of its
//! own; so at most one run of an address stands at once. A settle that
//! finds an end pending for an address with no run standing launches the
//! run inside that settle, and `flume wake <address>` does the same for
//! another tool's carrier; a wake of an address whose run is live or
//! waiting makes nothing and says so, and a launch refused because another
//! settle's run of the address now stands is that run, answered as waiting.
//! An address no source declares, two declare, whose stream the host does
//! not declare or whose entry is at fault is woken by nothing, and its
//! wake's refusal and status say why. An address a source declares carried
//! wakes nothing on this host, its ends kept pending for the tool that
//! carries them. flume decides nothing of what a run does. An address a
//! source gives a standing agent wakes no run, whatever its terminal finds
//! and whatever run of an earlier entry stands: a settle passes over it,
//! recording nothing, its ends delivered into that agent, and a carrier's
//! wake settles as any act does, launches nothing and answers that the
//! agent holds it, with where it lives and its pending ends; which agent
//! holds an address is its source's entry's at each delivery and each
//! wake. A role's run that
//! stalls with its own stream's answerer standing behind it, so its stall
//! reaches no one, is named under the host's addresses. A run whose entry
//! gives `repositories` is a standing role's, its checkouts read before
//! anything is made and its place made of them, as `standing_role.rs` says.

use crate::message::{is_message_key, sent};
use crate::standing::Standing;
use crate::start::Starts;
use crate::{
    what_ended, AddressStatus, Answer, Commit, Engine, PendingEnd, PendingMessage, RoleStatus,
    StandingRoleStatus, Woke,
};
use flume_seams::*;
use std::collections::BTreeMap;

impl Engine {
    /// Wakes the role's address for a carrier: its run launched where
    /// none stands, and otherwise the run that stands, nothing made; and,
    /// for an address its source gives a standing agent, nothing
    /// launched, answered held with where the agent lives and the ends
    /// pending for it (132; core.28).
    pub fn wake(&self, address: &str) -> Answer {
        if !is_address(address) {
            return Answer::refused(format!(
                "{address} names no role's address, which is <stream>/<role>: a role a source of \
                 the host declares for a stream the host declares"
            ));
        }
        self.settle_attended();
        let roles = self.host.roles();
        if let Some(reach) = self.reach(&mut Standing::of(&roles), address) {
            let every = self.every_held();
            return Answer::Held {
                address: address.into(),
                standing: reach.status,
                pending: pending_addresses(&every, &self.owing())
                    .remove(address)
                    .map(|status| status.pending)
                    .unwrap_or_default(),
            };
        }
        match self.wake_address(address, &roles) {
            Ok((woke, held)) => Answer::Woken {
                address: address.into(),
                woke,
                place: self.place_status(&held),
            },
            Err(reason) => Answer::refused(reason),
        }
    }

    /// The wake both the settle and a carrier call, over the roles the
    /// sources declare as `roles` read them: the address's run that
    /// stands, or its run launched, or why none was (132, 193; design 2).
    pub(crate) fn wake_address(
        &self,
        address: &str,
        roles: &HostRoles,
    ) -> Result<(Woke, HeldState), String> {
        let run = match roles.declared(address) {
            Ok(RoleEntry::Run(run)) => *run,
            Ok(RoleEntry::Standing(agent)) => {
                return Err(format!(
                    "{address} wakes no run: {} gives it the standing agent {}",
                    agent.source, agent.agent
                ))
            }
            Ok(RoleEntry::Carried(carried)) => {
                return Err(format!(
                    "{address} wakes nothing on this host: {} declares it carried, its run on \
                     another host",
                    carried.source
                ))
            }
            Err(why) => return Err(format!("{address} wakes nothing: {why}")),
        };
        if let Some(held) = self.run_of(address, &run) {
            if let Some(why) = self.being_removed(&held, address) {
                return Err(why);
            }
            // A run whose stage hibernates is resumed by a batch pending
            // at its address, and nothing is launched (213, 214).
            let held = match self.resume_by_delivery(address) {
                Some(id) => self.held(&id).unwrap_or(held),
                None => held,
            };
            return Ok((standing(&held), held));
        }
        // A standing role's checkouts are read before anything is made,
        // each at its repository's default branch (193; design 5).
        let checkouts = match run.repositories.as_slice() {
            [] => None,
            repositories => Some(self.checkouts_of(address, repositories)?),
        };
        let base = match (&checkouts, &run.base) {
            (Some(checkouts), _) => checkouts[0].base.clone(),
            (None, Some(base)) => base.clone(),
            (None, None) => self
                .history
                .default_branch(&run.repository)
                .ok_or_else(|| {
                    format!(
                        "the role {address} names no base, and git names no default branch of {}",
                        run.repository
                    )
                })?,
        };
        let launch = Launch {
            repository: run.repository.clone(),
            kind: role_kind(&run),
            name: run_name(address, &run),
            base,
            brief: run.brief.clone(),
            priority: run.priority,
            stream: Some(stream_of(address).into()),
            intent: run.intent.clone(),
            every_stage: run.agents.every_stage.clone(),
            settings: run.agents.stages.clone(),
            ..Launch::default()
        };
        // The run's make runs in the run's own task; the wake takes the run
        // once its make began, and reads its end without waiting on it.
        match self.make_place(&launch, Some(address), None, checkouts.as_deref()) {
            Ok(held) => Ok((Woke::Launched, held)),
            Err(reason) => match self.run_of(address, &run) {
                Some(held) => match self.being_removed(&held, address) {
                    Some(why) => Err(why),
                    None => Ok((standing(&held), held)),
                },
                None => Err(format!("the run of {address} was not launched: {reason}")),
            },
        }
    }

    /// Why the run `held` of `address` is not woken, where its removal is
    /// begun: why its make failed, where it did. A run being removed is
    /// woken again once it is gone.
    fn being_removed(&self, held: &HeldState, address: &str) -> Option<String> {
        if !held
            .effects
            .values()
            .any(|open| matches!(open.act, EffectAct::Remove { .. }))
        {
            return None;
        }
        let store = held.store_id().unwrap_or_default();
        Some(
            self.first_failure_of(store, crate::effects::First::Make)
                .unwrap_or_else(|| {
                    format!("the run {} of {address} is being removed", held.place.id)
                }),
        )
    }

    /// The run of the address that stands, a tidied earlier run aside: the
    /// place serving it, read first; else a place of no role's of the
    /// repository, kind and name its run would be made as, the kind's name
    /// as the kinds seam reads the role's `kind`, wherever it was made.
    fn run_of(&self, address: &str, run: &RoleRun) -> Option<HeldState> {
        let standing: Vec<HeldState> = self
            .every_held()
            .into_iter()
            .filter(|held| !matches!(held.phase, Phase::Tidied { .. }))
            .collect();
        if let Some(held) = standing
            .iter()
            .find(|held| held.role.as_deref() == Some(address))
        {
            return Some(held.clone());
        }
        let identity = role_kind(run);
        let kind = self
            .resolver
            .kinds()
            .read_named(&identity)
            .map_or(identity, |named| named.name);
        let short = format!("{kind}--{}", run_name(address, run));
        standing.into_iter().find(|held| {
            held.role.is_none()
                && held.place.materials.repository == run.repository
                && held.place.short() == short
        })
    }

    /// The settle's wake step (design 2): each role's address an end of
    /// the place stands pending for, and that nothing has handed it to, is
    /// woken, and why one was not is kept
    /// on the place for status, gone once it is woken; an address its
    /// source gives a standing agent or declares carried, the roles read
    /// once, is passed over, nothing launched and nothing kept (43, 132,
    /// 193; core.28).
    pub(crate) fn wake_roles(&self, id: &PlaceId) {
        let Some(read) = self.held(id) else {
            return;
        };
        let held = read;
        if matches!(held.phase, Phase::Making { .. }) {
            return;
        }
        // A drop's or a done's end stands pending for no role's address, so
        // it wakes no role; and an end anything handed to an address, a
        // notice, a wait or a run's inbox, wakes no run for it again, so a
        // run that never confirms wakes no run after it (43, 52, 114, 132,
        // S122; core.28).
        let owing = self.owing();
        let mut addresses: Vec<String> = vec![];
        for end in &held.ends {
            for address in end.pending(&held.place, &owing) {
                if is_address(&address)
                    && !end.handed_to(&held.place, &owing, &address)
                    && !addresses.contains(&address)
                {
                    addresses.push(address);
                }
            }
        }
        let roles = if addresses.is_empty() {
            HostRoles::default()
        } else {
            self.host.roles()
        };
        // Why an address no end now stands pending for was not woken goes.
        let kept: BTreeMap<String, String> = held
            .unwoken
            .iter()
            .filter(|(address, _)| addresses.contains(address))
            .map(|(address, why)| (address.clone(), why.clone()))
            .collect();
        if kept != held.unwoken {
            self.act_on(id, |_| {
                (
                    (),
                    vec![Commit::of("v1.RoleUnwoken").with("unwoken", &kept)],
                )
            });
        }
        for address in addresses {
            if matches!(
                roles.declared(&address),
                Ok(RoleEntry::Standing(_) | RoleEntry::Carried(_))
            ) {
                continue;
            }
            match self.wake_address(&address, &roles) {
                Err(why) => self.record_unwoken(id, &address, Some(why)),
                // A run whose make began is not woken where its make fails:
                // its end is read in this place's task as the run's events
                // are committed, and no task waits on it.
                Ok((Woke::Launched, run)) => self.unwoken_once_made(id, &address, &run),
                Ok(_) => self.record_unwoken(id, &address, None),
            }
        }
    }

    /// Records on the place `id` whether its end's address `address` was
    /// woken by the run `run`, whose make began: not woken, naming the
    /// failure, where the make failed; woken where it made the run. While
    /// the make runs, the edge runs this again in the place's task at the
    /// run's next commit, a minute on at most.
    fn unwoken_once_made(&self, id: &PlaceId, address: &str, run: &HeldState) {
        let store = run.store_id().unwrap_or_default().to_string();
        let made = run.place.id.clone();
        let seen = self.commits_of(&made);
        match self.make_ended(&made, &store) {
            Some(ended) => self.record_unwoken(id, address, ended.err()),
            None => {
                let (origin, address, run) = (id.clone(), address.to_string(), run.clone());
                self.after_commit(
                    &made,
                    seen,
                    crate::After::Run(
                        id.0.clone(),
                        Box::new(move |engine: &Engine| {
                            engine.unwoken_once_made(&origin, &address, &run);
                        }),
                    ),
                );
            }
        }
    }

    /// Records on the place `id` why its end's address `address` was not
    /// woken, `why`, or that it was, where that changes what it holds.
    fn record_unwoken(&self, id: &PlaceId, address: &str, why: Option<String>) {
        let Some(held) = self.held(id) else {
            return;
        };
        let mut unwoken = held.unwoken.clone();
        match why {
            Some(why) => {
                unwoken.insert(address.to_string(), why);
            }
            None => {
                unwoken.remove(address);
            }
        }
        if unwoken != held.unwoken {
            self.act_on(id, |_| {
                (
                    (),
                    vec![Commit::of("v1.RoleUnwoken").with("unwoken", &unwoken)],
                )
            });
        }
    }

    /// Each role's address an end stands pending for, of every place on
    /// the host, and each a source gives a standing agent, pending or
    /// not, as `roles`, read once for the status, declares them: with the
    /// run a source declares for it, its run standing and why it was not
    /// woken; for a standing address, where its agent lives, each
    /// terminal and part asked once; for a carried one, its entry; and,
    /// where no source declares anything for it, why (56, 132, 190, 193;
    /// core.15, core.28).
    pub(crate) fn addresses(&self, roles: &HostRoles, owing: &Owing) -> Vec<AddressStatus> {
        let every = self.every_held();
        let mut by = pending_addresses(&every, owing);
        for (address, stall) in unheard_stalls(&every) {
            by.entry(address.clone())
                .or_insert_with(|| AddressStatus::of(address))
                .stalled = Some(stall);
        }
        for (address, messages) in pending_messages(owing) {
            by.entry(address.clone())
                .or_insert_with(|| AddressStatus::of(address))
                .messages = messages;
        }
        // Each role's address a place whose work is not over reports to
        // (7, 214).
        for held in every
            .iter()
            .filter(|held| matches!(held.phase, Phase::Making { .. } | Phase::Live))
        {
            for address in held.place.recipients.iter().filter(|name| is_address(name)) {
                by.entry(address.clone())
                    .or_insert_with(|| AddressStatus::of(address.clone()));
            }
        }
        let mut standing = Standing::of(roles);
        for address in standing.addresses() {
            by.entry(address.clone())
                .or_insert_with(|| AddressStatus::of(address));
        }
        // Each address whose standing role's place stands, with since when
        // its stage hibernates (56, 193, 212).
        for held in every
            .iter()
            .filter(|held| !matches!(held.phase, Phase::Tidied { .. }))
            .filter(|held| held.place.standing_role())
        {
            let Some(address) = held.role.clone() else {
                continue;
            };
            let hibernating_since = held
                .current
                .filter(|index| held.stages[*index].state == StageState::Hibernating)
                .and_then(|index| held.stages[index].start.as_ref())
                .and_then(|start| start.hibernated.as_ref())
                .map(|hibernated| hibernated.since);
            by.entry(address.clone())
                .or_insert_with(|| AddressStatus::of(address))
                .standing_role = Some(StandingRoleStatus {
                place: held.place.id.clone(),
                hibernating_since,
            });
        }
        for status in by.values_mut() {
            status.standing = self
                .reach(&mut standing, &status.address)
                .map(|reach| reach.status);
            if status.standing.is_some() {
                status.unwoken = None;
            } else {
                match roles.declared(&status.address) {
                    Ok(RoleEntry::Run(run)) => {
                        status.role = Some(RoleStatus {
                            run: *run,
                            stream: stream_of(&status.address).to_string(),
                        })
                    }
                    Ok(RoleEntry::Carried(carried)) => status.carried = Some(carried),
                    Ok(RoleEntry::Standing(_)) => {}
                    Err(why) => status.wakes_nothing = Some(why),
                }
            }
            status.run = every
                .iter()
                .filter(|held| !matches!(held.phase, Phase::Tidied { .. }))
                .find(|held| held.role.as_deref() == Some(status.address.as_str()))
                .map(|held| held.place.id.clone());
            status.reporting = every
                .iter()
                .filter(|held| matches!(held.phase, Phase::Making { .. } | Phase::Live))
                .filter(|held| held.place.recipients.contains(&status.address))
                .map(|held| held.place.id.clone())
                .collect();
        }
        by.into_values().collect()
    }
}

impl Engine {
    /// Every place's held state on the host, tidied places' among them.
    fn every_held(&self) -> Vec<HeldState> {
        self.read_every().into_iter().collect()
    }
}

/// Each role's address an end of `every` stands pending for, with those
/// ends and why the last settle did not wake it, by the address (43,
/// 132).
fn pending_addresses(every: &[HeldState], owing: &Owing) -> BTreeMap<String, AddressStatus> {
    let mut by: BTreeMap<String, AddressStatus> = BTreeMap::new();
    for held in every {
        for end in &held.ends {
            for address in end.pending(&held.place, owing) {
                if !is_address(&address) {
                    continue;
                }
                let status = by
                    .entry(address.clone())
                    .or_insert_with(|| AddressStatus::of(address.clone()));
                status.pending.push(PendingEnd {
                    place: held.place.id.clone(),
                    key: end.of.end_key(),
                    what: what_ended(&end.of),
                });
                if status.unwoken.is_none() {
                    status.unwoken = held.unwoken.get(&address).cloned();
                }
            }
        }
    }
    by
}

/// Each message pending at a role's address, by the address, in the order
/// recorded: who sent it, when, its words' first line, each hand-over
/// and whether it is expired (43, 214).
fn pending_messages(owing: &Owing) -> BTreeMap<String, Vec<PendingMessage>> {
    let mut by: BTreeMap<String, Vec<PendingMessage>> = BTreeMap::new();
    for delivery in owing.in_order() {
        if !is_message_key(&delivery.key) {
            continue;
        }
        let (from, words) = sent(&delivery.message);
        for owed in &delivery.owed {
            by.entry(owed.recipient.clone())
                .or_default()
                .push(PendingMessage {
                    key: delivery.key.clone(),
                    from: from.clone(),
                    at: delivery.recorded_at,
                    line: words.lines().next().unwrap_or_default().to_string(),
                    handovers: delivery
                        .handovers
                        .iter()
                        .filter(|handover| handover.recipient == owed.recipient)
                        .cloned()
                        .collect(),
                    expired: owed.expired,
                });
        }
    }
    by
}

/// Each role's run of `every` that stands, by its address, whose newest
/// stall reached no recipient, its run being its own stream's answerer
/// or no role standing behind its stream, with that stall (130, 193).
fn unheard_stalls(every: &[HeldState]) -> Vec<(String, PendingEnd)> {
    every
        .iter()
        .filter(|held| !matches!(held.phase, Phase::Tidied { .. }))
        .filter_map(|held| {
            let address = held.role.clone()?;
            let stall = held
                .ends
                .iter()
                .rev()
                .find(|end| matches!(end.of, EndOf::Stall { .. }))?;
            stall
                .recipients(&held.place.recipients)
                .is_empty()
                .then(|| {
                    (
                        address,
                        PendingEnd {
                            place: held.place.id.clone(),
                            key: stall.of.end_key(),
                            what: what_ended(&stall.of),
                        },
                    )
                })
        })
        .collect()
}

impl AddressStatus {
    /// The address with nothing read of it yet.
    fn of(address: String) -> AddressStatus {
        AddressStatus {
            address,
            role: None,
            run: None,
            pending: vec![],
            unwoken: None,
            standing: None,
            carried: None,
            wakes_nothing: None,
            messages: vec![],
            reporting: vec![],
            stalled: None,
            standing_role: None,
        }
    }
}

/// The name a role's run is made under: its entry's `name`, else
/// `<stream>-<role>`, so two streams' runs of one role are two places (3,
/// 132, 193).
fn run_name(address: &str, run: &RoleRun) -> String {
    run.name
        .clone()
        .unwrap_or_else(|| format!("{}-{}", stream_of(address), role_of(address)))
}

/// The kind a role's run is launched as: its source's own, by the
/// identity `<source>/<kind>`, resolved and locked as a launch's kind is,
/// its version the locks' (154, 155, 193; core.34).
fn role_kind(run: &RoleRun) -> String {
    format!("{}/{}", run.source, run.kind)
}

/// A standing run as a wake answers it: live while its agent is, and
/// otherwise waiting, for room, on its caller, or for its launch to
/// finish (132).
fn standing(held: &HeldState) -> Woke {
    if held.phase == Phase::Live && held.live_start().is_some() {
        Woke::Live
    } else {
        Woke::Waiting
    }
}
