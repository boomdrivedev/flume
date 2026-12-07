//! A role's address that a standing agent holds
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
//! A source's roles file names the agent by the name its terminal knows
//! it by. flume seeks it in its address's stream, and a stream that the
//! host does not declare reaches nothing. It seeks it in that stream's
//! terminal, as a start reads it, and in the session that the entry
//! names, else the stream's own, as a start resolves it
//! (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
//! The terminal gives the session's agents by name, and the core counts
//! those of the entry's name. When it finds exactly one, that agent holds
//! the address. When it finds none or more than one, the address's ends
//! stay pending.
//! Each is read as the sources stand at each delivery and each status,
//! and nothing of where the agent was is kept, so an agent revived under
//! its name is found where it is. flume opens, starts, wakes and watches
//! nothing for the address.
//!
//! A command that names no recipient, run in a standing agent's pane,
//! acts as the address that the agent holds. The agent is the one that
//! its address's delivery reaches, at the session name that its stream's
//! terminal gives it. The command runs in its pane when that terminal
//! names the command's session so. An agent that its sources give
//! several addresses holds none by itself, and its command names which.

use crate::room::StreamRoom;
use crate::{Engine, StandingFound, StandingStatus};
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The host's standing entries as one delivery or one status reads them:
/// the entries read once, the streams the host declares read at the
/// first entry reached, and each part of a terminal asked for its agents
/// once.
pub(crate) struct Standing {
    entries: BTreeMap<String, StandingAgent>,
    streams: Option<BTreeMap<String, Stream>>,
    asked: Vec<Asked>,
}

/// A part of a terminal asked for its agents, and what it answered.
struct Asked {
    terminal: Arc<dyn Terminal>,
    session: Option<String>,
    agents: AgentsIn,
}

impl Standing {
    /// Each address the entries give a standing agent.
    pub fn addresses(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    /// The agents the part `session` of `terminal` holds, asked once for
    /// each terminal and part.
    fn agents_in(&mut self, terminal: &Arc<dyn Terminal>, session: Option<&str>) -> &AgentsIn {
        let at = match self.asked.iter().position(|asked| {
            std::ptr::addr_eq(Arc::as_ptr(&asked.terminal), Arc::as_ptr(terminal))
                && asked.session.as_deref() == session
        }) {
            Some(at) => at,
            None => {
                self.asked.push(Asked {
                    terminal: terminal.clone(),
                    session: session.map(str::to_string),
                    agents: terminal.agents_in(session),
                });
                self.asked.len() - 1
            }
        };
        &self.asked[at].agents
    }
}

/// A standing agent sought: where, and what was found, as status gives
/// it; and the terminal its one agent is reached on, none when none was
/// found.
pub(crate) struct Reach {
    pub status: StandingStatus,
    pub terminal: Option<Arc<dyn Terminal>>,
}

/// A recipient a notice can go to: the terminal that holds it, its state
/// there, and the session name the notice is sent to, a standing agent's
/// `at` or a session's own name.
#[derive(Clone)]
pub(crate) struct Reached {
    pub terminal: Arc<dyn Terminal>,
    pub state: AgentState,
    pub at: String,
}

/// What the agents `agents` give of the name `agent`: one, none, several
/// or not read.
fn count(agents: &AgentsIn, agent: &str) -> StandingFound {
    let agents = match agents {
        AgentsIn::Read { agents } => agents,
        AgentsIn::Unread { reason } => {
            return StandingFound::Unread {
                reason: reason.clone(),
            }
        }
    };
    let named: Vec<&NamedAgent> = agents.iter().filter(|named| named.name == agent).collect();
    match named.as_slice() {
        [] => StandingFound::None,
        [one] => StandingFound::One {
            at: one.at.clone(),
            state: one.state,
        },
        several => StandingFound::Several {
            count: several.len(),
        },
    }
}

impl Standing {
    /// The standing entries `roles` declares, read once for one status.
    pub(crate) fn of(roles: &HostRoles) -> Standing {
        Standing {
            entries: roles.standing(),
            streams: None,
            asked: vec![],
        }
    }
}

/// What the standing agent a command runs in holds: nothing, where the
/// command runs in no pane a standing agent of a declared address is
/// found at; the one address, with the agent and the source that
/// declares it; or, when the sources give the agent several addresses,
/// each of them, sorted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StandingHere {
    None,
    One {
        address: String,
        agent: String,
        source: String,
    },
    Several {
        agent: String,
        addresses: Vec<String>,
    },
}

impl StandingHere {
    /// What is held, when the agent holds at most one address; or the
    /// refusal of a command in the pane of an agent standing for several.
    pub(crate) fn refused(self) -> Result<StandingHere, String> {
        match self {
            StandingHere::Several { agent, addresses } => Err(several_words(&agent, &addresses)),
            held => Ok(held),
        }
    }

    /// The address held, none where none is; or the refusal of a command
    /// in the pane of an agent standing for several, naming the agent and
    /// each address and asking for `--recipient`.
    pub(crate) fn address(self) -> Result<Option<String>, String> {
        match self {
            StandingHere::None => Ok(None),
            StandingHere::One { address, .. } => Ok(Some(address)),
            StandingHere::Several { agent, addresses } => Err(several_words(&agent, &addresses)),
        }
    }
}

/// The refusal of a command naming no recipient in the pane of `agent`,
/// which stands for each of `addresses`.
pub(crate) fn several_words(agent: &str, addresses: &[String]) -> String {
    let named = match addresses {
        [] => String::new(),
        [one] => one.clone(),
        [before @ .., last] => format!("{} and {last}", before.join(", ")),
    };
    format!(
        "the agent {agent} this command runs in stands for {named}: name which with --recipient"
    )
}

impl Engine {
    /// The host's standing entries as its sources stand now, for one
    /// delivery or one status.
    pub(crate) fn standing(&self) -> Standing {
        Standing::of(&self.host.roles())
    }

    /// The standing agent the entries give `address`, sought in its
    /// address's stream's terminal and session; none when the entries
    /// name no standing agent for it
    /// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    pub(crate) fn reach(&self, standing: &mut Standing, address: &str) -> Option<Reach> {
        let entry = standing.entries.get(address)?.clone();
        let stream = stream_of(address).to_string();
        let declared = standing
            .streams
            .get_or_insert_with(|| self.host.streams())
            .get(&stream)
            .cloned();
        let session = match &entry.session {
            Some(name) => SessionHeld {
                name: Some(name.clone()),
                from: SessionFrom::Role,
            },
            None => {
                StreamRoom::of(&stream, declared.clone().unwrap_or_default()).own_session(&stream)
            }
        };
        let status = |terminal: Option<String>, found| StandingStatus {
            agent: entry.agent.clone(),
            stream: stream.clone(),
            session: session.clone(),
            terminal,
            found,
        };
        if declared.is_none() {
            return Some(Reach {
                status: status(
                    None,
                    StandingFound::Unread {
                        reason: format!("the host declares no stream {stream}"),
                    },
                ),
                terminal: None,
            });
        }
        let (terminal, named) = match self.stream_terminal(&stream) {
            Ok(found) => found,
            Err(reason) => {
                return Some(Reach {
                    status: status(
                        Some(self.host.display_for(&stream).multiplexer.profile),
                        StandingFound::Unread { reason },
                    ),
                    terminal: None,
                })
            }
        };
        let found = count(
            standing.agents_in(&terminal, session.name.as_deref()),
            &entry.agent,
        );
        let terminal = matches!(found, StandingFound::One { .. }).then_some(terminal);
        Some(Reach {
            status: status(Some(named.profile), found),
            terminal,
        })
    }

    /// What the standing agent the calling command runs in holds, read
    /// from the entries `standing` gives. Nothing is asked when the
    /// entries give no address a standing agent. For each address that
    /// does, in a stream the host declares, its stream's terminal is asked
    /// the session it names for the command. An address whose terminal
    /// names none is passed over unasked. Otherwise its agent is reached
    /// as a delivery reaches it, each part of a terminal asked once. The
    /// command's pane holds the address when that one agent is found at
    /// the session the terminal names for the command. An address none or
    /// several of whose agents are found, or whose part is not read, holds
    /// nothing, and nothing is kept.
    pub(crate) fn standing_here(&self, mut standing: Standing) -> StandingHere {
        if standing.entries.is_empty() {
            return StandingHere::None;
        }
        let mut held: Vec<(String, StandingAgent)> = vec![];
        for (address, entry) in standing.entries.clone() {
            let stream = stream_of(&address);
            if !standing
                .streams
                .get_or_insert_with(|| self.host.streams())
                .contains_key(stream)
            {
                continue;
            }
            let Some(session) = self
                .stream_terminal(stream)
                .ok()
                .and_then(|(terminal, _)| terminal.session())
            else {
                continue;
            };
            if let Some(Reach {
                terminal: Some(_),
                status:
                    StandingStatus {
                        found: StandingFound::One { at, .. },
                        ..
                    },
            }) = self.reach(&mut standing, &address)
            {
                if at == session {
                    held.push((address, entry));
                }
            }
        }
        match held.as_slice() {
            [] => StandingHere::None,
            [(address, entry)] => StandingHere::One {
                address: address.clone(),
                agent: entry.agent.clone(),
                source: entry.source.clone(),
            },
            [(_, entry), ..] => StandingHere::Several {
                agent: entry.agent.clone(),
                addresses: held.iter().map(|(address, _)| address.clone()).collect(),
            },
        }
    }

    /// Where a notice for `recipient` goes: the one standing agent the
    /// entries give it, when they give it one, and otherwise the first
    /// terminal the host binds that holds a session of its name. None when
    /// neither is found. None also while the session is a role's run whose
    /// current start has not taken its prompt, since a notice typed now
    /// would come before the prompt
    /// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt),
    /// or whose stage waits on its answer. Which agent holds an address is
    /// the configuration's at each delivery, so a standing agent takes an
    /// address's ends over a live run of an earlier entry.
    pub(crate) fn reached(&self, standing: &mut Standing, recipient: &str) -> Option<Reached> {
        match self.reach(standing, recipient) {
            Some(Reach {
                terminal: Some(terminal),
                status:
                    StandingStatus {
                        found: StandingFound::One { at, state },
                        ..
                    },
            }) => Some(Reached {
                terminal,
                state,
                at,
            }),
            Some(_) => None,
            None if is_address(recipient) && self.holds_back(recipient) => None,
            None => self
                .recipient_terminal(recipient)
                .map(|(terminal, state)| Reached {
                    terminal,
                    state,
                    at: recipient.to_string(),
                }),
        }
    }

    /// Whether the address's run stands taking nothing into its session:
    /// its current start live and its prompt not yet received, starting,
    /// started with its prompt sent or still to send, or read never begun,
    /// whose agent would take what is typed now as its prompt, its
    /// stage's own then never received; or its stage ended short and
    /// waiting on its answer, so a delivery is never taken for the answer.
    fn holds_back(&self, address: &str) -> bool {
        self.store.read_every().into_iter().any(|read| {
            let held = read.state;
            held.role.as_deref() == Some(address)
                && !matches!(held.phase, Phase::Tidied { .. })
                && (crate::open_sessions::waits_on_answer(&held).is_some()
                    || held.current.is_some_and(|index| {
                        held.stages[index]
                            .start
                            .as_ref()
                            .is_some_and(|start| start.live && start.prompt.received_at.is_none())
                    }))
        })
    }
}
