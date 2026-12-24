//! C01 deterministic kernel. Samples are technical fixtures, not world events.
pub mod causality;
pub mod circulation;
pub mod credit;
pub mod diagnostics;
pub mod economy;
pub mod electrical;
pub mod hamlet;
pub mod household;
pub mod justice;
pub mod labor;
pub mod media;
pub mod municipal;
pub mod physical;
pub mod regional;
pub mod review;
pub mod social;
pub mod supply;
pub mod water;
pub mod world;

use std::fmt;

const MAGIC: &[u8; 8] = b"ORDINA01";
const GAMMA: u64 = 0x9e3779b97f4a7c15;
pub const SNAPSHOT_LEN: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelError {
    TickOverflow,
    InvalidSnapshot,
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TickOverflow => write!(f, "simulation clock exhausted"),
            Self::InvalidSnapshot => write!(f, "invalid or incompatible kernel snapshot"),
        }
    }
}

impl std::error::Error for KernelError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kernel {
    seed: u64,
    tick: u64,
    rng_state: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    pub tick: u64,
    pub value: u64,
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

impl Kernel {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            tick: 0,
            rng_state: seed,
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn last_sample(&self) -> Option<Sample> {
        (self.tick != 0).then(|| Sample {
            tick: self.tick,
            value: mix(self.rng_state),
        })
    }

    pub fn advance(&mut self, steps: u64) -> Result<(), KernelError> {
        let tick = self
            .tick
            .checked_add(steps)
            .ok_or(KernelError::TickOverflow)?;
        // Equivalent to one stream draw per tick. No domain transitions exist yet.
        self.rng_state = self.rng_state.wrapping_add(GAMMA.wrapping_mul(steps));
        self.tick = tick;
        Ok(())
    }

    pub fn step(&mut self) -> Result<Sample, KernelError> {
        self.advance(1)?;
        Ok(Sample {
            tick: self.tick,
            value: mix(self.rng_state),
        })
    }

    pub fn snapshot(&self) -> [u8; SNAPSHOT_LEN] {
        let mut bytes = [0; SNAPSHOT_LEN];
        bytes[..8].copy_from_slice(MAGIC);
        bytes[8..16].copy_from_slice(&self.seed.to_le_bytes());
        bytes[16..24].copy_from_slice(&self.tick.to_le_bytes());
        bytes[24..32].copy_from_slice(&self.rng_state.to_le_bytes());
        bytes
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, KernelError> {
        if bytes.len() != SNAPSHOT_LEN || &bytes[..8] != MAGIC {
            return Err(KernelError::InvalidSnapshot);
        }
        let seed = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let tick = u64::from_le_bytes(bytes[16..24].try_into().unwrap());
        let rng_state = u64::from_le_bytes(bytes[24..32].try_into().unwrap());
        if rng_state != seed.wrapping_add(GAMMA.wrapping_mul(tick)) {
            return Err(KernelError::InvalidSnapshot);
        }
        Ok(Self {
            seed,
            tick,
            rng_state,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_stream_and_seed_replay() {
        let mut a = Kernel::new(0);
        let mut b = Kernel::new(0);
        assert_eq!(a.last_sample(), None);
        assert_eq!(a.step().unwrap().value, 0xe220a8397b1dcdaf);
        assert_eq!(a.last_sample(), Some(b.step().unwrap()));
        for _ in 0..1000 {
            assert_eq!(a.step(), b.step());
        }
        assert_eq!(a.snapshot(), b.snapshot());
        assert_ne!(a.snapshot(), Kernel::new(1).snapshot());
    }

    #[test]
    fn chunking_and_resume_match_uninterrupted() {
        for seed in [0, 1, 42, u64::MAX] {
            let mut original = Kernel::new(seed);
            for _ in 0..1000 {
                original.step().unwrap();
            }
            let mut partial = Kernel::new(seed);
            partial.advance(321).unwrap();
            let mut resumed = Kernel::restore(&partial.snapshot()).unwrap();
            resumed.advance(679).unwrap();
            assert_eq!(resumed, original);
            assert_eq!(resumed.step(), original.step());
        }
    }

    #[test]
    fn malformed_or_incompatible_snapshot_rejected() {
        let mut k = Kernel::new(42);
        k.advance(12).unwrap();
        let mut bytes = k.snapshot();
        assert!(Kernel::restore(&bytes[..31]).is_err());
        let mut longer = bytes.to_vec();
        longer.push(0);
        assert!(Kernel::restore(&longer).is_err());
        bytes[7] = b'2';
        assert!(Kernel::restore(&bytes).is_err());
        bytes = k.snapshot();
        bytes[31] ^= 1;
        assert!(Kernel::restore(&bytes).is_err());
    }

    #[test]
    fn overflow_rejection_is_atomic() {
        let mut k = Kernel::new(1);
        k.advance(u64::MAX).unwrap();
        let before = k;
        assert_eq!(k.step(), Err(KernelError::TickOverflow));
        assert_eq!(k, before);
        assert_eq!(Kernel::restore(&k.snapshot()).unwrap(), k);
    }
}
