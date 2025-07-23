use super::Register;
use arbitrary_int::u2;
use bitbybit::{bitenum, bitfield};
#[cfg(feature = "defmt")]
use defmt::Format;

// Bit field structures for key registers
#[bitfield(u8, debug, default = 0x00, defmt_fields)]
pub struct Operation {
    /// Reserved bits - not used and always set to 0
    #[bits(0..=1, r)]
    pub reserved: u2,
    /// Sets the margin state
    #[bits(2..=5, rw)]
    pub margin: Option<OperationMargin>,
    /// Controls the turnoff profile when ON_OFF_CONFIG is configured to require input from the CMD bit.
    /// 0b: Immediate Off. Power conversion stops immediately
    /// 1b: Soft Off. Power conversion continues for the TOFF_DELAY time, then output voltage is ramped down to 0V
    #[bit(6, rw)]
    pub soft_off: bool,
    /// Enable/disable power conversion when ON_OFF_CONFIG is configured to require input from the CMD bit.
    /// 0b: Disable power conversion
    /// 1b: Enable power conversion and enable Ignore Faults on MARGIN
    #[bit(7, rw)]
    pub on_off: bool,
}

impl Operation {
    pub const OFF: Self = Self::DEFAULT;
    pub const SOFT_OFF: Self = Self::DEFAULT.with_soft_off(true);
    pub const ON: Self = Self::DEFAULT.with_on_off(true);
}

impl Register for Operation {
    const ADDRESS: u8 = 0x01;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Margin state for the OPERATION register
#[bitenum(u4, exhaustive = false)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum OperationMargin {
    /// Margin OFF
    Off = 0b0000,
    /// Margin OFF (alternate value)
    OffAlt1 = 0b0001,
    /// Margin OFF (alternate value)
    OffAlt2 = 0b0010,
    /// Margin Low (Ignore Fault)
    LowIgnoreFault = 0b0101,
    /// Margin Low (Act on Fault)
    LowActOnFault = 0b0110,
    /// Margin High (Ignore Fault)
    HighIgnoreFault = 0b1001,
    /// Margin High (Act on Fault)
    HighActOnFault = 0b1010,
}
