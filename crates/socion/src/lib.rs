//! A deterministic social simulation on a shared virtual clock.

use std::collections::VecDeque;
use std::error::Error;
use std::fmt;

mod event;
mod person;

pub use event::{Event, Record};
use person::DEMO_NAMES;
pub use person::{Person, PersonId};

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
            people: person::residents(),
            now: 0,
            scheduled: VecDeque::new(),
            history: Vec::new(),
            follow: FollowState::Strangers,
            next_request_id: 1,
        };
        let [emma, alex, ..] = world.people;
        world.schedule(
            14 * 60 + 20,
            Action::Observe(Event::PhotoSeen { viewer: emma, photographer: alex }),
        );
        world.schedule(
            14 * 60 + 22,
            Action::Observe(Event::ProfileOpened { viewer: emma, owner: alex }),
        );
        world.schedule(
            14 * 60 + 25,
            Action::Observe(Event::PhotosBrowsed { viewer: emma, photographer: alex }),
        );
        world.schedule(14 * 60 + 28, Action::SendRequest);
        world.schedule(17 * 60 + 45, Action::ReturnToPlatform);
        world
    }

    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// Look up a resident without exposing mutable population state.
    pub fn person(&self, id: PersonId) -> Option<&Person> {
        self.people.iter().find(|person| person.id() == id)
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
            return Err(BackwardTime { current: self.now, requested: minute });
        }

        while let Some((due, action)) = self.scheduled.pop_front_if(|(due, _)| *due <= minute) {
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
        self.record(Event::FollowWithdrawn { requester: emma, recipient: alex });
        true
    }

    fn schedule(&mut self, minute: u64, action: Action) {
        let index = self.scheduled.partition_point(|&(due, _)| due <= minute);
        self.scheduled.insert(index, (minute, action));
    }

    fn record(&mut self, event: Event) {
        self.history.push(Record { minute: self.now, event });
    }

    fn execute(&mut self, action: Action) {
        if let Some(event) = self.apply(action) {
            self.record(event);
        }
    }

    fn apply(&mut self, action: Action) -> Option<Event> {
        let [emma, alex, ..] = self.people;
        let event = match action {
            Action::Observe(event) => event,
            Action::SendRequest => {
                let request = RequestId(self.next_request_id);
                self.next_request_id += 1;
                self.follow = FollowState::Pending(request);
                Event::FollowRequested { requester: emma, recipient: alex }
            }
            Action::ReturnToPlatform => {
                self.schedule_notice();
                Event::PlatformReturned { person: alex }
            }
            Action::Respond(request, step) => self.respond(request, step)?,
        };
        Some(event)
    }

    fn schedule_notice(&mut self) {
        if let FollowState::Pending(request) = self.follow {
            self.schedule(self.now + 3, Action::Respond(request, ResponseStep::Notice));
        }
    }

    fn respond(&mut self, request: RequestId, step: ResponseStep) -> Option<Event> {
        let [emma, alex, ..] = self.people;
        if self.follow != FollowState::Pending(request) {
            return None;
        }
        Some(match step {
            ResponseStep::Notice => {
                self.schedule(self.now + 2, Action::Respond(request, ResponseStep::Review));
                Event::RequestNoticed { requester: emma, recipient: alex }
            }
            ResponseStep::Review => {
                self.schedule(self.now + 3, Action::Respond(request, ResponseStep::Accept));
                Event::ProfileReviewed { viewer: alex, owner: emma }
            }
            ResponseStep::Accept => {
                self.follow = FollowState::Following;
                Event::FollowAccepted { requester: emma, recipient: alex }
            }
        })
    }
}
