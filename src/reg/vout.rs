use super::{FaultRetry, Register, SLinear11};
use arbitrary_int::i5;
use bitbybit::{bitenum, bitfield};
#[cfg(feature = "defmt")]
use defmt::Format;

/// Output voltage data format mode
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum VoutFormatMode {
    /// ULINEAR16 format
    ULinear16 = 0b00,
    /// Half-precision IEEE 754 floating point
    Float16 = 0b01,
    /// VID mode
    Vid = 0b10,
    /// DIRECT mode
    Direct = 0b11,
}

#[bitfield(u8, debug, default = 0x97, defmt_fields)]
pub struct VoutMode {
    /// 5-bit exponent for ULINEAR16 format (2's complement, -16 to +15).
    /// Used when mode bits indicate Linear format
    #[bits(0..=4, rw)]
    pub exponent: i5,
    /// Output voltage data format mode.
    #[bits(5..=6, rw)]
    pub mode: VoutFormatMode,
    /// Relative/Absolute format for fault and warning limits.
    /// 0b: Absolute format - limits are fixed voltage values
    /// 1b: Relative format - limits are relative to VOUT_COMMAND
    #[bit(7, rw)]
    pub relative: bool,
}

impl VoutMode {
    pub const LINEAR_MODE: u8 = 0x00;
}

impl Register for VoutMode {
    const ADDRESS: u8 = 0x20;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Output voltage command register (21h).
/// Sets the output voltage target via the PMBus interface.
/// Uses ULINEAR16 format where the exponent is stored in VOUT_MODE.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutCommand(pub u16);

impl VoutCommand {
    /// Create a new VoutCommand from raw mantissa value
    pub const fn from_raw(mantissa: u16) -> Self {
        Self(mantissa)
    }

    /// Get the raw mantissa value
    pub const fn mantissa(&self) -> u16 {
        self.0
    }

    /// Create a new VoutCommand from voltage in millivolts and exponent
    pub fn from_millivolts(voltage_mv: u32, exponent: i8) -> Self {
        // Calculate mantissa: mantissa = voltage_mv / (2^exponent)
        // For negative exponents: mantissa = voltage_mv * (2^(-exponent))

        let mantissa = if exponent.is_negative() {
            // Multiply by 2^(-exponent)
            (voltage_mv << (-exponent as u32)) / 1000
        } else {
            // Divide by 2^exponent
            (voltage_mv >> (exponent as u32)) / 1000
        };
        Self(mantissa as u16)
    }

    /// Convert to voltage in millivolts using the given exponent
    pub fn to_millivolts(&self, exponent: i8) -> u32 {
        // voltage_mv = mantissa * (2^exponent)
        if exponent.is_negative() {
            // Divide by 2^(-exponent)
            (self.0 as u32 * 1000) >> (-exponent as u32)
        } else {
            // Multiply by 2^exponent
            (self.0 as u32 * 1000) << (exponent as u32)
        }
    }

    /// Calculate the best exponent for a given voltage in millivolts
    /// Returns an exponent in the range -4 to -12
    pub fn calculate_exponent(voltage_mv: u32) -> i8 {
        // Find the highest exponent that keeps mantissa <= 65535
        // Start with -4 (coarsest resolution) and go down to -12 (finest)
        for exp in (-4i8..=-12).rev() {
            let mantissa = (voltage_mv << (-exp as u32)) / 1000;
            if mantissa <= u16::MAX as u32 {
                return exp;
            }
        }
        -12 // Use finest resolution if nothing else works
    }
}

impl Register for VoutCommand {
    const ADDRESS: u8 = 0x21;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output voltage maximum limit register (24h).
/// Sets an upper limit on the output voltage.
/// Uses ULINEAR16 format where the exponent is stored in VOUT_MODE.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutMax(pub u16);

impl VoutMax {
    /// Create a new VoutMax from raw mantissa value
    pub const fn from_raw(mantissa: u16) -> Self {
        Self(mantissa)
    }

    /// Get the raw mantissa value
    pub const fn mantissa(&self) -> u16 {
        self.0
    }

    /// Create a new VoutMax from voltage in millivolts and exponent
    pub fn from_millivolts(voltage_mv: u32, exponent: i8) -> Self {
        let cmd = VoutCommand::from_millivolts(voltage_mv, exponent);
        Self(cmd.0)
    }

    /// Convert to voltage in millivolts using the given exponent
    pub fn to_millivolts(&self, exponent: i8) -> u32 {
        VoutCommand(self.0).to_millivolts(exponent)
    }
}

impl From<VoutCommand> for VoutMax {
    fn from(cmd: VoutCommand) -> Self {
        Self(cmd.0)
    }
}

impl Register for VoutMax {
    const ADDRESS: u8 = 0x24;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output voltage minimum limit register (2Bh).
/// Sets a lower limit on the output voltage.
/// Uses ULINEAR16 format where the exponent is stored in VOUT_MODE.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutMin(pub u16);

impl VoutMin {
    /// Create a new VoutMin from raw mantissa value
    pub const fn from_raw(mantissa: u16) -> Self {
        Self(mantissa)
    }

    /// Get the raw mantissa value
    pub const fn mantissa(&self) -> u16 {
        self.0
    }

    /// Create a new VoutMin from voltage in millivolts and exponent
    pub fn from_millivolts(voltage_mv: u32, exponent: i8) -> Self {
        let cmd = VoutCommand::from_millivolts(voltage_mv, exponent);
        Self(cmd.0)
    }

    /// Convert to voltage in millivolts using the given exponent
    pub fn to_millivolts(&self, exponent: i8) -> u32 {
        VoutCommand(self.0).to_millivolts(exponent)
    }
}

impl From<VoutCommand> for VoutMin {
    fn from(cmd: VoutCommand) -> Self {
        Self(cmd.0)
    }
}

impl Register for VoutMin {
    const ADDRESS: u8 = 0x2b;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output voltage trim register (22h).
/// Applies a fixed offset voltage to the output voltage command value.
/// Uses SLINEAR16 format with fixed exponent -12.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutTrim {
    /// Mantissa value (signed 16-bit)
    mantissa: i16,
}

impl VoutTrim {
    /// Create a new VoutTrim from raw mantissa value
    pub const fn from_raw(mantissa: i16) -> Self {
        Self { mantissa }
    }

    /// Get the raw mantissa value
    pub const fn mantissa(&self) -> i16 {
        self.mantissa
    }

    /// Create a new VoutTrim from offset voltage in millivolts
    pub fn from_millivolts(offset_mv: i32) -> Self {
        // VOUT_TRIM uses fixed exponent -12
        // voltage_volts = mantissa * 2^(-12)
        // voltage_mv = mantissa * 2^(-12) * 1000
        // mantissa = voltage_mv / (2^(-12) * 1000) = voltage_mv * 2^12 / 1000
        let mantissa = ((offset_mv << 12) / 1000) as i16;
        Self { mantissa }
    }

    /// Convert to offset voltage in millivolts
    pub fn to_millivolts(&self) -> i32 {
        // VOUT_TRIM uses fixed exponent -12
        // voltage_volts = mantissa * 2^(-12)
        // voltage_mv = mantissa * 2^(-12) * 1000
        ((self.mantissa as i32) * 1000) >> 12
    }
}

impl Register for VoutTrim {
    const ADDRESS: u8 = 0x22;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.mantissa.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self {
            mantissa: i16::from_le_bytes(data),
        })
    }
}

/// Output voltage scale loop register (29h).
/// Allows PMBus devices to map between the commanded voltage and the voltage at the control circuit input.
/// In the TPS546D24S, this also programs an internal precision resistor divider.
/// Uses SLinear11 format.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutScaleLoop(pub SLinear11);

impl VoutScaleLoop {
    /// Create a new VoutScaleLoop from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new VoutScaleLoop from a scale factor
    pub fn from_scale(scale: f32) -> Self {
        // Choose an appropriate exponent based on the scale value
        // For typical scale values around 1.0, exponent -7 gives good resolution
        let exponent = -7i8;
        let mantissa = (scale * (1i32 << (-exponent as u32)) as f32) as i16;
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(exponent));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the scale factor
    pub fn to_scale(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for VoutScaleLoop {
    const ADDRESS: u8 = 0x29;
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

/// Output voltage margin high register (25h).
/// Sets the voltage for 'Margin High' operation.
/// Uses ULINEAR16 format where the exponent is stored in VOUT_MODE.
/// Can be relative or absolute based on VOUT_MODE.relative bit.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutMarginHigh(pub u16);

impl VoutMarginHigh {
    /// Create a new VoutMarginHigh from raw mantissa value
    pub const fn from_raw(mantissa: u16) -> Self {
        Self(mantissa)
    }

    /// Get the raw mantissa value
    pub const fn mantissa(&self) -> u16 {
        self.0
    }

    /// Create a new VoutMarginHigh from voltage in millivolts and exponent
    pub fn from_millivolts(voltage_mv: u32, exponent: i8) -> Self {
        let cmd = VoutCommand::from_millivolts(voltage_mv, exponent);
        Self(cmd.0)
    }

    /// Convert to voltage in millivolts using the given exponent
    pub fn to_millivolts(&self, exponent: i8) -> u32 {
        VoutCommand(self.0).to_millivolts(exponent)
    }
}

impl From<VoutCommand> for VoutMarginHigh {
    fn from(cmd: VoutCommand) -> Self {
        Self(cmd.0)
    }
}

impl Register for VoutMarginHigh {
    const ADDRESS: u8 = 0x25;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output voltage margin low register (26h).
/// Sets the voltage for 'Margin Low' operation.
/// Uses ULINEAR16 format where the exponent is stored in VOUT_MODE.
/// Can be relative or absolute based on VOUT_MODE.relative bit.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutMarginLow(pub u16);

impl VoutMarginLow {
    /// Create a new VoutMarginLow from raw mantissa value
    pub const fn from_raw(mantissa: u16) -> Self {
        Self(mantissa)
    }

    /// Get the raw mantissa value
    pub const fn mantissa(&self) -> u16 {
        self.0
    }

    /// Create a new VoutMarginLow from voltage in millivolts and exponent
    pub fn from_millivolts(voltage_mv: u32, exponent: i8) -> Self {
        let cmd = VoutCommand::from_millivolts(voltage_mv, exponent);
        Self(cmd.0)
    }

    /// Convert to voltage in millivolts using the given exponent
    pub fn to_millivolts(&self, exponent: i8) -> u32 {
        VoutCommand(self.0).to_millivolts(exponent)
    }
}

impl From<VoutCommand> for VoutMarginLow {
    fn from(cmd: VoutCommand) -> Self {
        Self(cmd.0)
    }
}

impl Register for VoutMarginLow {
    const ADDRESS: u8 = 0x26;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output undervoltage fault response options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum VoutUvFaultResponse {
    /// Ignore undervoltage fault
    Ignore = 0b00,
    /// Shutdown after delay
    ShutdownAfterDelay = 0b01,
    /// Shutdown immediately
    ShutdownImmediately = 0b10,
    /// Invalid/Unsupported
    Invalid = 0b11,
}

/// Output undervoltage delay time options
#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum VoutUvDelay {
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

/// Output undervoltage fault response configuration register (45h)
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct VoutUvFaultResponseReg {
    /// Output undervoltage delay time. 0d: Shutdown delay of one PWM_CLK. 1d: Shutdown delay of one PWM_CLK. 2d-4d: Shutdown delay of three PWM_CLK. 5d-7d: Shutdown delay of seven PWM_CLK.
    #[bits(0..=2, rw)]
    pub vo_uv_dly: VoutUvDelay,
    /// Output undervoltage retry. 0d: Do not restart (latch off). 1d-6d: Restart up to 1-6 times. 7d: Restart indefinitely.
    #[bits(3..=5, rw)]
    pub vo_uv_retry: FaultRetry,
    /// Output undervoltage response. 00b: Ignore. 01b: Shutdown after Delay. 10b: Shutdown Immediately. Other: Invalid/Unsupported.
    #[bits(6..=7, rw)]
    pub vo_uv_resp: VoutUvFaultResponse,
}

impl Register for VoutUvFaultResponseReg {
    const ADDRESS: u8 = 0x45;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Output overvoltage fault limit register (40h).
/// Sets the value of the output voltage that causes an output overvoltage fault.
/// Sets a threshold relative to the current VOUT_COMMAND.
/// Hardware supports values from 105% to 140% of VOUT_COMMAND in 2.5% steps.
/// Format is per VOUT_MODE.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutOvFaultLimit(pub u16);

impl VoutOvFaultLimit {
    /// Default value from table: 024Dh (589d)
    pub const DEFAULT: Self = Self(0x024d);

    /// Create from raw ULINEAR16 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Get the raw ULINEAR16 value
    pub fn raw_value(&self) -> u16 {
        self.0
    }
}

impl Register for VoutOvFaultLimit {
    const ADDRESS: u8 = 0x40;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output undervoltage fault limit register (44h).
/// Sets the value of the output voltage that causes an undervoltage fault.
/// This value is relative to the current VOUT_COMMAND.
/// Hardware supports values from 60% to 95% of VOUT_COMMAND in 2.5% steps.
/// Format is per VOUT_MODE.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutUvFaultLimit(pub u16);

impl VoutUvFaultLimit {
    /// Default value from table: 01B2h (434d)
    pub const DEFAULT: Self = Self(0x01b2);

    /// Create from raw ULINEAR16 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Get the raw ULINEAR16 value
    pub fn raw_value(&self) -> u16 {
        self.0
    }
}

impl Register for VoutUvFaultLimit {
    const ADDRESS: u8 = 0x44;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output overvoltage warning limit register (42h).
/// Sets the value of the output voltage that causes an output voltage high warning.
/// This value is relative to the current VOUT_COMMAND.
/// Hardware supports values from 103% to 116% of VOUT_COMMAND in 1% steps.
/// Format is per VOUT_MODE.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutOvWarnLimit(pub u16);

impl VoutOvWarnLimit {
    /// Default value from table: 022Eh (558d)
    pub const DEFAULT: Self = Self(0x022e);

    /// Create from raw ULINEAR16 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Get the raw ULINEAR16 value
    pub fn raw_value(&self) -> u16 {
        self.0
    }
}

impl Register for VoutOvWarnLimit {
    const ADDRESS: u8 = 0x42;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output undervoltage warning limit register (43h).
/// Sets the value of the output voltage that causes an output voltage low warning.
/// This value is relative to the current VOUT_COMMAND.
/// Hardware supports values from 84% to 97% of VOUT_COMMAND in 1% steps.
/// Format is per VOUT_MODE.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct VoutUvWarnLimit(pub u16);

impl VoutUvWarnLimit {
    /// Default value from table: 01CCh (460d)
    pub const DEFAULT: Self = Self(0x01cc);

    /// Create from raw ULINEAR16 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Get the raw ULINEAR16 value
    pub fn raw_value(&self) -> u16 {
        self.0
    }
}

impl Register for VoutUvWarnLimit {
    const ADDRESS: u8 = 0x43;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}

/// Output overvoltage delay options (HICCUP period)
#[bitenum(u3, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum VoutOvDelay {
    /// TON_RISE
    TonRise = 0,
    /// 1 times TON_RISE
    TonRise1x = 1,
    /// 2 times TON_RISE
    TonRise2x = 2,
    /// 3 times TON_RISE
    TonRise3x = 3,
    /// 4 times TON_RISE
    TonRise4x = 4,
    /// 5 times TON_RISE
    TonRise5x = 5,
    /// 6 times TON_RISE
    TonRise6x = 6,
    /// 7 times TON_RISE
    TonRise7x = 7,
}

/// Output overvoltage fault response options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum VoutOvFaultResponse {
    /// Ignore overvoltage fault
    Ignore = 0b00,
    /// Shutdown and retry
    ShutdownAndRetry = 0b01,
    /// Shutdown and retry (duplicate)
    ShutdownAndRetryAlt = 0b10,
    /// Invalid/Unsupported
    Invalid = 0b11,
}

/// Output overvoltage fault response configuration register (41h)
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct VoutOvFaultResponseReg {
    /// HICCUP period delay
    #[bits(0..=2, rw)]
    pub vo_ov_delay: VoutOvDelay,
    /// Retry attempts
    #[bits(3..=5, rw)]
    pub vo_ov_retry: FaultRetry,
    /// Output overvoltage response
    #[bits(6..=7, rw)]
    pub vo_ov_resp: VoutOvFaultResponse,
}

impl Register for VoutOvFaultResponseReg {
    const ADDRESS: u8 = 0x41;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}
