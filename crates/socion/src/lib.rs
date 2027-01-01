//! A deterministic social simulation on a shared virtual clock.

use std::collections::VecDeque;
use std::error::Error;
use std::fmt;

const DEMO_NAMES: [&str; 50] = [
    "Emma", "Alex", "Sofia", "Amina", "Arman", "Avery", "Ayden", "Bianca", "Carmen", "Daria",
    "Diego", "Elias", "Eva", "Farah", "Gabriel", "Hana", "Hugo", "Imani", "Ines", "Ira", "Isaac",
    "Jade", "Jasper", "Jin", "Jonas", "Kian", "Lara", "Leo", "Lina", "Maya", "Mika", "Mina",
    "Nadia", "Nico", "Noah", "Nora", "Omar", "Pavel", "Rafi", "Rey", "Rina", "Rosa", "Samir",
    "Sara", "Tariq", "Tessa", "Theo", "Yara", "Yuki", "Zara",
];

/// A distinct resident of the demo world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Person(&'static str);

impl Person {
    pub fn name(&self) -> &'static str {
        self.0
    }
}

impl fmt::Display for Person {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// An action that occurred in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    PhotoSeen {
        viewer: Person,
        photographer: Person,
    },
    ProfileOpened {
        viewer: Person,
        owner: Person,
    },
    PhotosBrowsed {
        viewer: Person,
        photographer: Person,
    },
    FollowRequested {
        requester: Person,
        recipient: Person,
    },
    PlatformReturned {
        person: Person,
    },
    RequestNoticed {
        requester: Person,
        recipient: Person,
    },
    ProfileReviewed {
        viewer: Person,
        owner: Person,
    },
    FollowAccepted {
        requester: Person,
        recipient: Person,
    },
    FollowWithdrawn {
        requester: Person,
        recipient: Person,
    },
}

impl fmt::Display for Event {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::PhotoSeen {
                viewer,
                photographer,
            } => {
                write!(formatter, "{viewer} sees a photo by {photographer}.")
            }
            Self::ProfileOpened { viewer, owner } => {
                write!(formatter, "{viewer} opens {owner}'s profile.")
            }
            Self::PhotosBrowsed {
                viewer,
                photographer,
            } => {
                write!(
                    formatter,
                    "{viewer} looks at more photos by {photographer}."
                )
            }
            Self::FollowRequested {
                requester,
                recipient,
            } => {
                write!(formatter, "{requester} sends {recipient} a follow request.")
            }
            Self::PlatformReturned { person } => {
                write!(formatter, "{person} returns to the platform.")
            }
            Self::RequestNoticed {
                requester,
                recipient,
            } => {
                write!(
                    formatter,
                    "{recipient} notices {requester}'s follow request."
                )
            }
            Self::ProfileReviewed { viewer, owner } => {
                write!(formatter, "{viewer} looks at {owner}'s profile.")
            }
            Self::FollowAccepted {
                requester,
                recipient,
            } => {
                write!(
                    formatter,
                    "{recipient} accepts {requester}'s follow request."
                )
            }
            Self::FollowWithdrawn {
                requester,
                recipient,
            } => {
                write!(
                    formatter,
                    "{requester} withdraws her follow request to {recipient}."
                )
            }
        }
    }
}

/// A history entry timestamped in virtual minutes from midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    pub minute: u64,
    pub event: Event,
}

/// The requested time is earlier than the world's current minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackwardTime {
    current: u64,
    requested: u64,
}

impl fmt::Display for BackwardTime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "cannot move time backward from minute {} to {}",
            self.current, self.requested
        )
    }
}

impl Error for BackwardTime {}

#[derive(Clone, Copy, PartialEq, Eq)]
struct RequestId(u64);

#[derive(Clone, Copy, PartialEq, Eq)]
enum FollowState {
    Strangers,
    Pending(RequestId),
    Following,
}

#[derive(Clone, Copy)]
enum ResponseStep {
    Notice,
    Review,
    Accept,
}

#[derive(Clone, Copy)]
enum Action {
    Observe(Event),
    SendRequest,
    ReturnToPlatform,
    Respond(RequestId, ResponseStep),
}

/// One population, timeline, and history for the scripted demo.
pub struct World {
    people: [Person; DEMO_NAMES.len()],
    now: u64,
    scheduled: VecDeque<(u64, Action)>,
    history: Vec<Record>,
    follow: FollowState,
    next_request_id: u64,
}

impl World {
    /// Start the fifty residents as strangers at midnight.
    pub fn demo() -> Self {
        let mut world = Self {
            people: DEMO_NAMES.map(Person),
            now: 0,
            scheduled: VecDeque::new(),
            history: Vec::new(),
            follow: FollowState::Strangers,
            next_request_id: 1,
        };
        let [emma, alex, ..] = world.people;
        world.schedule(
            14 * 60 + 20,
            Action::Observe(Event::PhotoSeen {
                viewer: emma,
                photographer: alex,
            }),
        );
        world.schedule(
            14 * 60 + 22,
            Action::Observe(Event::ProfileOpened {
                viewer: emma,
                owner: alex,
            }),
        );
        world.schedule(
            14 * 60 + 25,
            Action::Observe(Event::PhotosBrowsed {
                viewer: emma,
                photographer: alex,
            }),
        );
        world.schedule(14 * 60 + 28, Action::SendRequest);
        world.schedule(17 * 60 + 45, Action::ReturnToPlatform);
        world
    }

    pub fn people(&self) -> &[Person] {
        &self.people
    }

    pub fn population(&self) -> usize {
        self.people.len()
    }

    /// The current virtual minute from midnight.
    pub fn now(&self) -> u64 {
        self.now
    }

    pub fn history(&self) -> &[Record] {
        &self.history
    }

    /// Whether Emma follows Alex.
    pub fn is_following(&self) -> bool {
        self.follow == FollowState::Following
    }

    /// Execute all scheduled actions through `minute`, including that minute.
    ///
    /// Returns an error and leaves the world unchanged if `minute` is earlier
    /// than the current time.
    pub fn advance_to(&mut self, minute: u64) -> Result<(), BackwardTime> {
        if minute < self.now {
            return Err(BackwardTime {
                current: self.now,
                requested: minute,
            });
        }

        while let Some(&(due, action)) = self.scheduled.front() {
            if due > minute {
                break;
            }
            self.scheduled.pop_front();
            self.now = due;
            self.execute(action);
        }
        self.now = minute;
        Ok(())
    }

    /// Withdraw Emma's pending request at the current minute, if one exists.
    pub fn withdraw(&mut self) -> bool {
        let FollowState::Pending(_) = self.follow else {
            return false;
        };
        self.follow = FollowState::Strangers;
        let [emma, alex, ..] = self.people;
        self.record(Event::FollowWithdrawn {
            requester: emma,
            recipient: alex,
        });
        true
    }

    fn schedule(&mut self, minute: u64, action: Action) {
        let index = self.scheduled.partition_point(|&(due, _)| due <= minute);
        self.scheduled.insert(index, (minute, action));
    }

    fn record(&mut self, event: Event) {
        self.history.push(Record {
            minute: self.now,
            event,
        });
    }

    fn execute(&mut self, action: Action) {
        let [emma, alex, ..] = self.people;
        let event = match action {
            Action::Observe(event) => event,
            Action::SendRequest => {
                let request = RequestId(self.next_request_id);
                self.next_request_id += 1;
                self.follow = FollowState::Pending(request);
                Event::FollowRequested {
                    requester: emma,
                    recipient: alex,
                }
            }
            Action::ReturnToPlatform => {
                if let FollowState::Pending(request) = self.follow {
                    self.schedule(self.now + 3, Action::Respond(request, ResponseStep::Notice));
                }
                Event::PlatformReturned { person: alex }
            }
            Action::Respond(request, step) => {
                if self.follow != FollowState::Pending(request) {
                    return;
                }
                match step {
                    ResponseStep::Notice => {
                        self.schedule(self.now + 2, Action::Respond(request, ResponseStep::Review));
                        Event::RequestNoticed {
                            requester: emma,
                            recipient: alex,
                        }
                    }
                    ResponseStep::Review => {
                        self.schedule(self.now + 3, Action::Respond(request, ResponseStep::Accept));
                        Event::ProfileReviewed {
                            viewer: alex,
                            owner: emma,
                        }
                    }
                    ResponseStep::Accept => {
                        self.follow = FollowState::Following;
                        Event::FollowAccepted {
                            requester: emma,
                            recipient: alex,
                        }
                    }
                }
            }
        };
        self.record(event);
    }
}
