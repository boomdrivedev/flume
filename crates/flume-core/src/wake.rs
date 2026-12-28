//! Role addresses and the wake. A role's address is `<stream>/<role>`,
//! each part a word of letters, digits, `.`, `_` and `-`. It names the
//! role that a source of the host declares, in the roles file its
//! declaration names, for a stream that the host declares. Any other
//! recipient's name is a session's
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
//! What a source declares for an address is read as its roles file
//! stands at each wake: a run, a standing agent, or the address carried
//! to another host. A run is a place of its source's own kind, launched
//! as the identity `<source>/<kind>`, and resolved and locked as a
//! launch's kind is. Its version is the locks', and it carries no
//! declaration of its own (nothing-from-outside-runs-unlocked). It runs
//! in its repository, on its base (the repository's default branch when
//! it names none), named by its entry's `name`, else `<stream>-<role>`,
//! so two streams' runs of one role are two places. It runs in its
//! address's stream, at its priority, serving its entry's intent, and
//! its agents take its entry's settings as a launch's do. It takes its
//! brief when the entry gives one, the address as its role and as its
//! agents' session name, and no recipient of its own. So at most one run
//! of an address stands at once
//! (one-live-place-for-each-repository-kind-and-name). A run that stands is
//! found by its role, whatever name its entry gives now. A settle
//! that finds an end pending for an address with no run standing
//! launches the run inside that settle, and `flume wake <address>` does
//! the same for another tool's carrier. A wake of an address whose run is
//! live or waiting makes nothing and says so. A launch refused because
//! another settle's run of the address now stands is that run, answered
//! as waiting. An address that no source declares, that two declare,
//! whose stream the host does not declare, or whose entry is at fault, is
//! woken by nothing, and its wake's refusal and status say why. An
//! address that a source declares carried wakes nothing on this host, and
//! its ends are kept pending for the tool that carries them. flume
//! decides nothing of what a run does. An address that a source gives a
//! standing agent wakes no run, whatever its terminal finds and whatever
//! run of an earlier entry stands. A settle passes over it and records
//! nothing, and its ends are delivered into that agent. A carrier's wake
//! settles as any act does, launches nothing, and answers that the agent
//! holds it, with where it lives and its pending ends. Which agent holds
//! an address is its source's entry's at each delivery and each wake. A
//! role's run that stalls, with its own stream's answerer standing behind
//! it so that its stall reaches no one, is named under the host's
//! addresses (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
//! A run whose entry gives `repositories` is a standing role's: its
//! checkouts are read before anything is made, and its place is made of
//! them, as `standing_role.rs` says.

use crate::deliveries::AgentRead;
use crate::joined::SharedState;
use crate::machine::asks::requests::RolesUnwoken;
use crate::message::is_message_key;
use crate::standing::Standing;
use crate::start::Starts;
use crate::{
    what_ended, AddressStatus, Answer, Engine, MessageState, PendingEnd, RoleStatus,
    StandingRoleStatus, Woke,
};
use flume_seams::limits::PlaceName;
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};

impl Engine {
    /// Wakes the role's address for a carrier: its run launched where
    /// none stands, and otherwise the run that stands, nothing made; and,
    /// for an address its source gives a standing agent, nothing
    /// launched, answered held with where the agent lives and the ends
    /// pending for it.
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
    /// stands, or its run launched, or why none was.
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
            // A run whose stage hibernates is resumed by a batch pending
            // at its address, and nothing is launched.
            let held = match self.resume_by_delivery(address) {
                Some(id) => self
                    .store
                    .read(&id)
                    .map_or(held, |read| read.state.into_owned()),
                None => held,
            };
            return Ok((standing(&held), held));
        }
        // A standing role's checkouts are read before anything is made,
        // each at its repository's default branch.
        let checkouts = match run.repositories.as_slice() {
            [] => None,
            repositories => Some(self.checkouts_of(address, repositories)?),
        };
        let base = match (&checkouts, &run.base) {
            (Some(checkouts), _) => checkouts[0].base.clone(),
            (None, Some(base)) => base.clone(),
            (None, None) => self
                .launch_default_branch(&run.repository)
                .map_err(|unmade| {
                    format!(
                        "the role {address} names no base, and git names no default branch of {}: {}",
                        run.repository, unmade.words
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
            priority_from: PriorityFrom::Role,
            stream: Some(stream_of(address).into()),
            intent: run.intent.clone(),
            intent_brief: run.intent_brief.clone(),
            every_stage: run.agents.every_stage.clone(),
            settings: run.agents.stages.clone(),
            ..Launch::default()
        };
        let again = self.store.tried_again();
        match self.make_place(&launch, Some(address), None, None, checkouts.as_deref()) {
            Ok(held) => {
                again.over(&launch_of(address));
                Ok((Woke::Launched, held))
            }
            Err(unmade) => match self.run_of(address, &run) {
                Some(held) => Ok((standing(&held), held)),
                None => {
                    again.refused(&launch_of(address), self.host.now());
                    Err(format!(
                        "the run of {address} was not launched: {}",
                        unmade.words
                    ))
                }
            },
        }
    }

    /// Whether a settle wakes the role at `address` now: a launch of it that
    /// was refused is asked again after a longer wait each time, since each
    /// try writes into the computer's store. A carrier's wake asks at once.
    pub(crate) fn wakes_now(&self, address: &str) -> bool {
        let again = self.store.tried_again();
        again.due(&launch_of(address), self.host.now())
    }

    /// The run of the address that stands, a tidied document of an
    /// earlier run aside: the place serving it, read first, so a run made
    /// under another name than its entry gives now is found; else a place of no
    /// role's of the repository, kind and name its run would be made as,
    /// the kind's name as the kinds seam reads the role's `kind`, wherever
    /// it was made.
    fn run_of(&self, address: &str, run: &RoleRun) -> Option<HeldState> {
        let standing: Vec<SharedState> = self
            .every_held()
            .into_iter()
            .filter(|held| !matches!(held.phase, Phase::Tidied { .. }))
            .collect();
        if let Some(held) = standing
            .iter()
            .find(|held| held.role.as_deref() == Some(address))
        {
            return Some(held.clone().into_owned());
        }
        let identity = role_kind(run);
        let kind = self
            .resolver
            .kinds()
            .read_named(&identity)
            .map_or(identity, |named| named.name);
        let short = format!("{kind}--{}", run_name(address, run));
        standing
            .into_iter()
            .find(|held| {
                held.role.is_none()
                    && held.place.repository == run.repository
                    && held.place.short() == short
            })
            .map(SharedState::into_owned)
    }

    /// The settle's wake step. Each role's address that an end of the
    /// place stands pending for, and that has not read it, is woken,
    /// whether or not a notice covered it, so a run that ended before it
    /// read its inbox is followed by another
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it). Why one was not woken is kept on the place for status, and
    /// goes once it is woken. An address that its source gives a standing
    /// agent or declares carried, the roles read once, is passed over:
    /// nothing is launched and nothing is kept
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    pub(crate) fn wake_roles(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        if matches!(held.phase, Phase::Making { .. }) {
            return;
        }
        // A drop's or a done's end stands pending for no role's address, so
        // it wakes no role; and an end that an address read, by a run's
        // prompt, its inbox or a wait, wakes no run for it again, so a run
        // that never confirms wakes no run after it.
        let owing = self.owing();
        let mut addresses: Vec<String> = vec![];
        for end in &held.ends {
            for address in end.pending(&held.place, &owing) {
                if is_address(&address)
                    && !end.read_by(&held.place, &owing, &address)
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
        let mut unwoken = BTreeMap::new();
        for address in addresses {
            if matches!(
                roles.declared(&address),
                Ok(RoleEntry::Standing(_) | RoleEntry::Carried(_))
            ) {
                continue;
            }
            // A launch that was refused is asked again after a wait, and its
            // reason stands meanwhile.
            if !self.wakes_now(&address) {
                if let Some(reason) = held.unwoken.get(&address) {
                    unwoken.insert(address, reason.clone());
                }
                continue;
            }
            if let Err(reason) = self.wake_address(&address, &roles) {
                unwoken.insert(address, reason);
            }
        }
        if unwoken != held.unwoken {
            self.ask(id, RolesUnwoken { unwoken });
        }
    }

    /// Each role's address an end stands pending for, of `every` place on
    /// the host, and each a source gives a standing agent, pending or
    /// not, as `roles`, read once for the status, declares them: with the
    /// run a source declares for it, its run standing and why it was not
    /// woken; for a standing address, where its agent lives, each
    /// terminal and part asked once; for a carried one, its entry; and,
    /// where no source declares anything for it, why. `agents` holds what
    /// was read of the agent of each place, by the place's path.
    pub(crate) fn addresses(
        &self,
        every: &[SharedState],
        roles: &HostRoles,
        owing: &Owing,
        agents: &BTreeMap<PlaceId, AgentRead>,
    ) -> Vec<AddressStatus> {
        let mut by = pending_addresses(every, owing);
        for (address, stall) in unheard_stalls(every) {
            by.entry(address.clone())
                .or_insert_with(|| AddressStatus::of(address))
                .stalled = Some(stall);
        }
        for address in messaged_addresses(owing) {
            by.entry(address.clone())
                .or_insert_with(|| AddressStatus::of(address));
        }
        // Each role's address a place whose work is not over reports to.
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
        // its stage hibernates.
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
            let standing = status.standing.as_ref().map(|standing| &standing.found);
            let run = every
                .iter()
                .filter(|held| matches!(held.phase, Phase::Making { .. } | Phase::Live))
                .find(|held| held.role.as_deref() == Some(status.address.as_str()));
            let agent = run.and_then(|held| agents.get(&held.place.id)).copied();
            let run = run.map(|held| &**held);
            status.messages = self
                .messages_at(&status.address, run, agent, standing, owing)
                .into_iter()
                .filter(|message| message.state != MessageState::Confirmed)
                .collect();
        }
        by.into_values().collect()
    }
}

impl Engine {
    /// Every place's held state on the host, tidied documents among them.
    pub(crate) fn every_held(&self) -> Vec<SharedState> {
        self.store
            .read_every()
            .into_iter()
            .map(|read| read.state)
            .collect()
    }
}

/// Each role's address an end of `every` stands pending for, with those
/// ends and why the last settle did not wake it, by the address.
fn pending_addresses(every: &[SharedState], owing: &Owing) -> BTreeMap<String, AddressStatus> {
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

/// Each role's address a message is pending at.
fn messaged_addresses(owing: &Owing) -> BTreeSet<String> {
    owing
        .in_order()
        .filter(|delivery| is_message_key(&delivery.key))
        .flat_map(|delivery| &delivery.owed)
        .map(|owed| owed.recipient.clone())
        .filter(|address| is_address(address))
        .collect()
}

/// Each role's run of `every` that stands, by its address, whose newest
/// stall reached no recipient, its run being its own stream's answerer
/// or no role standing behind its stream, with that stall.
fn unheard_stalls(every: &[SharedState]) -> Vec<(String, PendingEnd)> {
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

/// What the launch of the role at `address` is called while it is refused.
fn launch_of(address: &str) -> String {
    format!("the launch of {address}")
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
/// `<stream>-<role>`, so two streams' runs of one role are two places,
/// shortened where a place's name could not hold it.
fn run_name(address: &str, run: &RoleRun) -> String {
    run.name.clone().unwrap_or_else(|| {
        let whole = format!("{}-{}", stream_of(address), role_of(address));
        PlaceName::made(&run.kind, &whole).map_or(whole, |name| name.as_str().to_string())
    })
}

/// The kind a role's run is launched as: its source's own, by the
/// identity `<source>/<kind>`, resolved and locked as a launch's kind is,
/// its version the locks' (nothing-from-outside-runs-unlocked).
fn role_kind(run: &RoleRun) -> String {
    format!("{}/{}", run.source, run.kind)
}

/// A standing run as a wake answers it: live while its agent is, and
/// otherwise waiting, for room, on its caller, or for its launch to
/// finish.
fn standing(held: &HeldState) -> Woke {
    if held.phase == Phase::Live && held.live_start().is_some() {
        Woke::Live
    } else {
        Woke::Waiting
    }
}
