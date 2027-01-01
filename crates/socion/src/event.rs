use crate::Person;
use std::fmt;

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
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::PhotoSeen { viewer, photographer } => {
                write!(out, "{viewer} sees a photo by {photographer}.")
            }
            Self::ProfileOpened { viewer, owner } => {
                write!(out, "{viewer} opens {owner}'s profile.")
            }
            Self::PhotosBrowsed { viewer, photographer } => {
                write!(out, "{viewer} looks at more photos by {photographer}.")
            }
            Self::FollowRequested { requester, recipient } => {
                write!(out, "{requester} sends {recipient} a follow request.")
            }
            Self::PlatformReturned { person } => {
                write!(out, "{person} returns to the platform.")
            }
            Self::RequestNoticed { requester, recipient } => {
                write!(out, "{recipient} notices {requester}'s follow request.")
            }
            Self::ProfileReviewed { viewer, owner } => {
                write!(out, "{viewer} looks at {owner}'s profile.")
            }
            Self::FollowAccepted { requester, recipient } => {
                write!(out, "{recipient} accepts {requester}'s follow request.")
            }
            Self::FollowWithdrawn { requester, recipient } => {
                write!(
                    out,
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
