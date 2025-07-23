mod operation;
pub use operation::*;

mod capability;
pub use capability::*;

mod info;
pub use info::*;

mod status;
pub use status::*;

mod write_protect;
pub use write_protect::*;

mod phase;
pub use phase::*;

mod on_off_config;
pub use on_off_config::*;

mod vout;
pub use vout::*;

mod mfr;
pub use mfr::*;

mod fault;
pub use fault::*;

mod config;
pub use config::*;

mod power;
pub use power::*;

use arbitrary_int::{i5, i11};
use bitbybit::{bitenum, bitfield};
#[cfg(feature = "defmt")]
use defmt::Format;

pub trait Register: Sized {
    const ADDRESS: u8;
    const WIDTH: usize;

    fn to_i2c(&self) -> [u8; Self::WIDTH];
    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self>;
}

/// Generic retry options used by various fault response registers
#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum FaultRetry {
    /// Do not restart (latch off)
    NoRestart = 0,
    /// Restart up to 1 time
    Restart1 = 1,
    /// Restart up to 2 times
    Restart2 = 2,
    /// Restart up to 3 times
    Restart3 = 3,
    /// Restart up to 4 times
    Restart4 = 4,
    /// Restart up to 5 times
    Restart5 = 5,
    /// Restart up to 6 times
    Restart6 = 6,
    /// Restart indefinitely
    RestartIndefinitely = 7,
}

#[bitfield(u16, debug, default = 0, defmt_fields)]
#[derive(PartialEq)]
pub struct SLinear11 {
    #[bits(0..=10, rw)]
    pub mantissa: i11,
    #[bits(11..=15, rw)]
    pub exponent: i5,
}

#[bitfield(u32, debug, default = 0, defmt_fields)]
#[derive(PartialEq)]
pub struct SLinear16 {
    #[bits(0..=15, rw)]
    pub mantissa: i16,
    #[bits(16..=20, rw)]
    pub exponent: i5,
}

impl From<SLinear11> for f32 {
    fn from(value: SLinear11) -> Self {
        let exponent = value.exponent().value();
        let mantissa = value.mantissa().value();

        (mantissa as f32) * libm::powf(2.0_f32, exponent as f32)
    }
}
