use super::Register;
use arbitrary_int::u2;
use bitbybit::bitfield;

/// Device capabilities reported by the CAPABILITY (19h) command.
/// This is a read-only register that indicates PMBus features supported by the device.
#[bitfield(u8, debug, default = 0xD0, defmt_fields)]
pub struct Capability {
    /// Reserved bits - always 0
    #[bits(0..=1, r)]
    pub reserved: u2,
    /// AVSBus support.
    /// 0b: Device does not support AVSBus
    /// 1b: Device supports AVSBus
    #[bit(2, r)]
    pub avsbus: bool,
    /// Reserved for format bit
    #[bit(3, r)]
    pub format: bool,
    /// SMBALERT# support.
    /// 0b: Device does not support SMBALERT#
    /// 1b: Device supports SMBALERT#
    #[bit(4, r)]
    pub smbalert: bool,
    /// Maximum supported bus speed.
    /// 00b: 100 kHz only
    /// 01b: 400 kHz
    /// 10b: Reserved
    /// 11b: Reserved
    #[bits(5..=6, r)]
    pub max_bus_speed: u2,
    /// Packet Error Checking (PEC) support.
    /// 0b: Device does not support PEC
    /// 1b: Device supports PEC
    #[bit(7, r)]
    pub pec: bool,
}

impl Register for Capability {
    const ADDRESS: u8 = 0x19;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}
