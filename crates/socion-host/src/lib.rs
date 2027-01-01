//! Host pacing for one owned world. Samples are cumulative since attachment.
use socion::World;
use std::{fmt, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rate {
    Paused,
    Half,
    Normal,
    Ten,
    Hundred,
    Thousand,
}

impl Rate {
    fn half_units(self) -> u128 {
        match self {
            Self::Paused => 0,
            Self::Half => 1,
            Self::Normal => 2,
            Self::Ten => 20,
            Self::Hundred => 200,
            Self::Thousand => 2000,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ClockError {
    BackwardSample,
    Overflow,
}

impl fmt::Display for ClockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BackwardSample => "elapsed sample moved backwards",
            Self::Overflow => "virtual minute exceeds u64",
        })
    }
}

impl std::error::Error for ClockError {}

pub struct PacedWorld {
    world: World,
    rate: Rate,
    last: Duration,
    half_nanos: u128,
}

impl PacedWorld {
    /// Attach at the current virtual minute with a zero elapsed sample.
    pub fn new(world: World, rate: Rate) -> Self {
        Self {
            world,
            rate,
            last: Duration::ZERO,
            half_nanos: 0,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Apply at the last processed minute, including while paused.
    pub fn withdraw(&mut self) -> bool {
        self.world.withdraw()
    }

    /// Process through the sample at the old rate before switching.
    pub fn set_rate(&mut self, sample: Duration, rate: Rate) -> Result<(), ClockError> {
        self.advance(sample)?;
        self.rate = rate;
        Ok(())
    }

    /// Reject backward or unrepresentable samples without consuming elapsed time.
    pub fn advance(&mut self, sample: Duration) -> Result<(), ClockError> {
        const MINUTE: u128 = 120_000_000_000;
        let delta = sample
            .checked_sub(self.last)
            .ok_or(ClockError::BackwardSample)?;
        // Even Duration::MAX in nanoseconds scaled by 2000 fits in u128.
        let total = self.half_nanos + delta.as_nanos() * self.rate.half_units();
        let target = u128::from(self.world.now()) + total / MINUTE;
        let minute = u64::try_from(target).map_err(|_| ClockError::Overflow)?;
        self.world
            .advance_to(minute)
            .expect("unsigned elapsed minutes cannot go backwards");
        self.last = sample;
        self.half_nanos = total % MINUTE;
        Ok(())
    }
}
