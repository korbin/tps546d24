use super::{FaultRetry, Register, SLinear11};
use bitbybit::{bitenum, bitfield};
#[cfg(feature = "defmt")]
use defmt::Format;

/// Output overcurrent delay options
#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum IoutOcDelay {
    /// Shutdown delay of one PWM_CLK
    Delay1PwmClk = 0,
    /// Shutdown delay of one PWM_CLK
    Delay1PwmClkAlt = 1,
    /// Shutdown delay of three PWM_CLK
    Delay3PwmClk2 = 2,
    /// Shutdown delay of three PWM_CLK
    Delay3PwmClk3 = 3,
    /// Shutdown delay of three PWM_CLK
    Delay3PwmClk4 = 4,
    /// Shutdown delay of seven PWM_CLK
    Delay7PwmClk5 = 5,
    /// Shutdown delay of seven PWM_CLK
    Delay7PwmClk6 = 6,
    /// Shutdown delay of seven PWM_CLK
    Delay7PwmClk7 = 7,
}

/// Input overvoltage delay options
#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum VinOvDelay {
    /// Shutdown delay of one PWM_CLK
    Delay1PwmClk = 0,
    /// Shutdown delay of one PWM_CLK
    Delay1PwmClkAlt = 1,
    /// Shutdown delay of three PWM_CLK
    Delay3PwmClk2 = 2,
    /// Shutdown delay of three PWM_CLK
    Delay3PwmClk3 = 3,
    /// Shutdown delay of three PWM_CLK
    Delay3PwmClk4 = 4,
    /// Shutdown delay of seven PWM_CLK
    Delay7PwmClk5 = 5,
    /// Shutdown delay of seven PWM_CLK
    Delay7PwmClk6 = 6,
    /// Shutdown delay of seven PWM_CLK
    Delay7PwmClk7 = 7,
}

/// Output overcurrent fault response options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum IoutOcFaultResponse {
    /// Ignore overcurrent fault
    Ignore = 0b00,
    /// Ignore overcurrent fault (duplicate)
    IgnoreAlt = 0b01,
    /// Shutdown after delay
    ShutdownAfterDelay = 0b10,
    /// Shutdown immediately
    ShutdownImmediately = 0b11,
}

/// Output overcurrent fault response configuration register (47h)
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct IoutOcFaultResponseReg {
    /// Output overcurrent delay time
    #[bits(0..=2, rw)]
    pub io_oc_delay: IoutOcDelay,
    /// Output overcurrent retry
    #[bits(3..=5, rw)]
    pub io_oc_retry: FaultRetry,
    /// Output overcurrent response
    #[bits(6..=7, rw)]
    pub io_oc_resp: IoutOcFaultResponse,
}

impl Register for IoutOcFaultResponseReg {
    const ADDRESS: u8 = 0x47;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Input overvoltage fault response options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum VinOvFaultResponse {
    /// Ignore input overvoltage fault
    Ignore = 0b00,
    /// Delayed shutdown
    DelayedShutdown = 0b01,
    /// Immediate shutdown
    ImmediateShutdown = 0b10,
    /// Invalid
    Invalid = 0b11,
}

/// Input overvoltage fault response configuration register (56h)
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct VinOvFaultResponseReg {
    /// PVIN overvoltage delay time
    #[bits(0..=2, rw)]
    pub vin_ovf_dly: VinOvDelay,
    /// PVIN overvoltage retry
    #[bits(3..=5, rw)]
    pub vin_ovf_retry: FaultRetry,
    /// PVIN overvoltage fault response
    #[bits(6..=7, rw)]
    pub vinovf_resp: VinOvFaultResponse,
}
impl Register for VinOvFaultResponseReg {
    const ADDRESS: u8 = 0x56;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// TON_MAX fault delay options
#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum TonMaxDelay {
    /// Shutdown delay of 1ms
    Delay1ms = 0,
    /// Shutdown delay of 1ms
    Delay1msAlt1 = 1,
    /// Shutdown delay of 2ms
    Delay2ms = 2,
    /// Shutdown delay of 3ms
    Delay3ms = 3,
    /// Shutdown delay of 4ms
    Delay4ms = 4,
    /// Shutdown delay of 5ms
    Delay5ms = 5,
    /// Shutdown delay of 6ms
    Delay6ms = 6,
    /// Shutdown delay of 7ms
    Delay7ms = 7,
}

/// TON_MAX fault response configuration register (63h)
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct TonMaxFaultResponseReg {
    /// TON_MAX delay time
    #[bits(0..=2, rw)]
    pub tonmax_delay: TonMaxDelay,
    /// TON_MAX fault retry
    #[bits(3..=5, rw)]
    pub tonmax_retry: FaultRetry,
    /// TON_MAX fault response
    #[bits(6..=7, rw)]
    pub tonmax_resp: TonMaxFaultResponse,
}

impl Register for TonMaxFaultResponseReg {
    const ADDRESS: u8 = 0x63;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}
/// TON_MAX fault response options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum TonMaxFaultResponse {
    /// Ignore TON_MAX fault
    Ignore = 0b00,
    /// Continue operating for delay time, then shutdown/restart
    ContinueThenShutdown = 0b01,
    /// Shutdown immediately
    ShutdownImmediately = 0b10,
    /// Invalid (reserved)
    Invalid = 0b11,
}

/// Overtemperature fault response configuration register (50h)
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct OtFaultResponseReg {
    /// Overtemperature delay time. 0d: Shutdown delay of 10ms. 1d-7d: Shutdown delay of 1-7 ms.
    #[bits(0..=2, rw)]
    pub ot_delay: OtDelay,
    /// Overtemperature retry. 0d: Do not restart (latch off). 1d-6d: Restart up to 1-6 times. 7d: Restart indefinitely.
    #[bits(3..=5, rw)]
    pub ot_retry: FaultRetry,
    /// Overtemperature fault response. 00b: Ignore. 01b: Delayed Shutdown. 10b: Immediate Shutdown. 11b: Shutdown until Temperature is below OT_WARN_LIMIT, then restart.
    #[bits(6..=7, rw)]
    pub otf_resp: OtFaultResponse,
}

impl Register for OtFaultResponseReg {
    const ADDRESS: u8 = 0x50;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Overtemperature fault response options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum OtFaultResponse {
    /// Ignore overtemperature fault
    Ignore = 0b00,
    /// Delayed shutdown on overtemperature fault
    DelayedShutdown = 0b01,
    /// Immediate shutdown on overtemperature fault
    ImmediateShutdown = 0b10,
    /// Shutdown until temperature is below OT_WARN_LIMIT, then restart
    ShutdownUntilCool = 0b11,
}

/// Output overcurrent fault limit register (46h).
/// Sets the value of the output current that causes an overcurrent fault.
/// Analog hardware supports current limits from 8 A to 62 A in 2-A steps per phase.
/// Uses SLinear11 format with exponent -2.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct IoutOcFaultLimit(pub SLinear11);

impl IoutOcFaultLimit {
    /// Default value from table: F0D0h (208d = 52A with exponent -2)
    pub const DEFAULT: Self = Self(SLinear11::new_with_raw_value(0xF0D0));

    /// Create a new IoutOcFaultLimit from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new IoutOcFaultLimit from a current in Amperes
    pub fn from_amperes(amps: f32) -> Self {
        // IOUT_OC_FAULT_LIMIT uses exponent -2 according to datasheet
        // This gives 0.25A resolution (2^-2 = 0.25)
        let mantissa = (amps * 4.0) as i16; // multiply by 2^2
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(-2));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the current in Amperes
    pub fn to_amperes(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for IoutOcFaultLimit {
    const ADDRESS: u8 = 0x46;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(SLinear11::new_with_raw_value(u16::from_le_bytes(
            data,
        ))))
    }
}

/// Output overcurrent warning limit register (4Ah).
/// Sets the value of the output current that causes an overcurrent warning.
/// Analog hardware supports current limits from 8 A to 62 A in 2-A steps per phase.
/// Uses SLinear11 format with exponent -2.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct IoutOcWarnLimit(pub SLinear11);

impl IoutOcWarnLimit {
    /// Default value from table: F0A0h (160d = 40A with exponent -2)
    pub const DEFAULT: Self = Self(SLinear11::new_with_raw_value(0xF0A0));

    /// Create a new IoutOcWarnLimit from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new IoutOcWarnLimit from a current in Amperes
    pub fn from_amperes(amps: f32) -> Self {
        // IOUT_OC_WARN_LIMIT uses exponent -2 according to datasheet
        // This gives 0.25A resolution (2^-2 = 0.25)
        let mantissa = (amps * 4.0) as i16; // multiply by 2^2
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(-2));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the current in Amperes
    pub fn to_amperes(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for IoutOcWarnLimit {
    const ADDRESS: u8 = 0x4A;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(SLinear11::new_with_raw_value(u16::from_le_bytes(
            data,
        ))))
    }
}

/// Overtemperature fault limit register (4Fh).
/// Sets the value of the temperature limit that causes an overtemperature fault.
/// The NVM supports values from 0°C to 160°C in 1°C steps.
/// Uses SLinear11 format with exponent 0.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct OtFaultLimit(pub SLinear11);

impl OtFaultLimit {
    /// Default value from table: 0096h (150d = 150°C with exponent 0)
    pub const DEFAULT: Self = Self(SLinear11::new_with_raw_value(0x0096));

    /// Create a new OtFaultLimit from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new OtFaultLimit from a temperature in degrees Celsius
    pub fn from_celsius(celsius: f32) -> Self {
        // OT_FAULT_LIMIT uses exponent 0 according to datasheet
        // This gives 1°C resolution
        let mantissa = celsius as i16;
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(0));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the temperature in degrees Celsius
    pub fn to_celsius(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for OtFaultLimit {
    const ADDRESS: u8 = 0x4F;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(SLinear11::new_with_raw_value(u16::from_le_bytes(
            data,
        ))))
    }
}

/// Overtemperature warning limit register (51h).
/// Sets the value of the temperature limit that causes an overtemperature warning.
/// The NVM supports values from 0°C to 160°C in 1°C steps.
/// Uses SLinear11 format with exponent 0.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct OtWarnLimit(pub SLinear11);

impl OtWarnLimit {
    /// Default value from table: 007Dh (125d = 125°C with exponent 0)
    pub const DEFAULT: Self = Self(SLinear11::new_with_raw_value(0x007D));

    /// Create a new OtWarnLimit from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new OtWarnLimit from a temperature in degrees Celsius
    pub fn from_celsius(celsius: f32) -> Self {
        // OT_WARN_LIMIT uses exponent 0 according to datasheet
        // This gives 1°C resolution
        let mantissa = celsius as i16;
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(0));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the temperature in degrees Celsius
    pub fn to_celsius(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for OtWarnLimit {
    const ADDRESS: u8 = 0x51;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(SLinear11::new_with_raw_value(u16::from_le_bytes(
            data,
        ))))
    }
}

/// Overtemperature delay time options
#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum OtDelay {
    /// Shutdown delay of 10ms
    Delay10ms = 0,
    /// Shutdown delay of 1ms
    Delay1ms = 1,
    /// Shutdown delay of 2ms
    Delay2ms = 2,
    /// Shutdown delay of 3ms
    Delay3ms = 3,
    /// Shutdown delay of 4ms
    Delay4ms = 4,
    /// Shutdown delay of 5ms
    Delay5ms = 5,
    /// Shutdown delay of 6ms
    Delay6ms = 6,
    /// Shutdown delay of 7ms
    Delay7ms = 7,
}
