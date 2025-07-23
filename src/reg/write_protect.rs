use super::Register;
use bitbybit::bitenum;
#[cfg(feature = "defmt")]
use defmt::Format;

/// Write protection levels for the WRITE_PROTECT (10h) command.
/// The register uses specific byte values.
#[bitenum(u8, exhaustive = false)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum WriteProtect {
    /// Enable writes to all commands
    Disable = 0x00,
    /// Disable writes except to WRITE_PROTECT, OPERATION, ON_OFF_CONFIG, STORE_USER_ALL, and VOUT_COMMAND
    Level1 = 0x20,
    /// Disable writes except to WRITE_PROTECT, OPERATION, and STORE_USER_ALL
    Level2 = 0x40,
    /// Disable writes except to WRITE_PROTECT and STORE_USER_ALL
    Level3 = 0x80,
}

impl WriteProtect {
    pub const DEFAULT: Self = Self::Disable;
}

impl Register for WriteProtect {
    const ADDRESS: u8 = 0x10;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Self::new_with_raw_value(data[0]).ok()
    }
}
