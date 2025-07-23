use super::Register;
use arbitrary_int::u3;
use bitbybit::bitfield;

#[bitfield(u8, debug, default = 0x17, defmt_fields)]
pub struct OnOffConfig {
    /// CONTROL pin turn-off delay configuration.
    /// 0b: When commanded OFF by CONTROL pin, continue regulating for TOFF_DELAY time, then ramp output to 0V
    /// 1b: When commanded OFF by CONTROL pin, stop power conversion immediately
    #[bit(0, rw)]
    pub delay: bool,
    /// CONTROL pin polarity.
    /// 0b: CONTROL pin has active low polarity
    /// 1b: CONTROL pin has active high polarity
    #[bit(1, rw)]
    pub polarity: bool,
    /// Control pin enable.
    /// 0b: Ignore CONTROL pin to start/stop power conversion
    /// 1b: Act on CONTROL pin (and OPERATION Command if configured by bit 3) to start/stop power conversion
    #[bit(2, rw)]
    pub cp: bool,
    /// OPERATION command enable.
    /// 0b: Ignore OPERATION Command to start/stop power conversion
    /// 1b: Act on OPERATION Command (and CONTROL pin if configured by CP) to start/stop power conversion
    #[bit(3, rw)]
    pub cmd: bool,
    /// Power-up configuration.
    /// 0b: Unit starts power conversion any time input power is present regardless of CONTROL pin state
    /// 1b: Act on CONTROL pin and/or OPERATION command to start/stop power conversion
    #[bit(4, rw)]
    pub pu: bool,
    /// Reserved bits - not used and always set to 0
    #[bits(5..=7, r)]
    pub reserved: u3,
}

impl OnOffConfig {
    pub const CMD_ONLY: Self = Self::DEFAULT.with_cmd(true).with_pu(true);
    pub const CNTL_PIN_ONLY: Self = Self::DEFAULT.with_cp(true).with_pu(true);
    pub const CMD_OR_CNTL: Self = Self::DEFAULT.with_cmd(true).with_cp(true).with_pu(true);
    pub const CMD_AND_CNTL: Self = Self::DEFAULT.with_cmd(true).with_cp(true).with_pu(true);
    pub const CMD_AND_CNTL_INVERTED: Self = Self::DEFAULT
        .with_cmd(true)
        .with_cp(true)
        .with_pu(true)
        .with_polarity(true);
}

impl Register for OnOffConfig {
    const ADDRESS: u8 = 0x02;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}
