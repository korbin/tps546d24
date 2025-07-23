use super::{Register, SLinear11};

/// Frequency switch register (33h).
/// Sets the switching frequency of the active channel in kHz.
/// Uses SLinear11 format.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FrequencySwitch(pub SLinear11);

impl FrequencySwitch {
    /// Create a new FrequencySwitch from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new FrequencySwitch from a frequency in kHz
    pub fn from_khz(freq_khz: f32) -> Self {
        // The datasheet mentions the switching frequency is in kHz
        // Choose an appropriate exponent based on the frequency range
        // For typical switching frequencies (100-1000 kHz), exponent 0 works well
        let mantissa = freq_khz as i16;
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(0));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the frequency in kHz
    pub fn to_khz(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for FrequencySwitch {
    const ADDRESS: u8 = 0x33;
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

/// VIN_ON register (35h).
/// Sets the input voltage at which the unit must start power conversion.
/// Hardware supports values from 2.50 V to 18.25 V in 0.25-V steps.
/// Uses SLinear11 format with exponent -2.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VinOn(pub SLinear11);

impl VinOn {
    /// Create a new VinOn from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new VinOn from a voltage in Volts
    pub fn from_volts(volts: f32) -> Self {
        // VIN_ON uses exponent -2 according to datasheet
        // This gives 0.25V resolution (2^-2 = 0.25)
        let mantissa = (volts * 4.0) as i16; // multiply by 2^2
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(-2));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the voltage in Volts
    pub fn to_volts(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for VinOn {
    const ADDRESS: u8 = 0x35;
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

/// VIN_OFF register (36h).
/// Sets the PVIN input voltage at which the unit must stop power conversion.
/// Hardware supports values from 2.25 V to 18.25 V in 0.25-V steps.
/// Uses SLinear11 format with exponent -2.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VinOff(pub SLinear11);

impl VinOff {
    /// Create a new VinOff from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new VinOff from a voltage in Volts
    pub fn from_volts(volts: f32) -> Self {
        // VIN_OFF uses exponent -2 according to datasheet
        // This gives 0.25V resolution (2^-2 = 0.25)
        let mantissa = (volts * 4.0) as i16; // multiply by 2^2
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(-2));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the voltage in Volts
    pub fn to_volts(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for VinOff {
    const ADDRESS: u8 = 0x36;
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

/// VIN_OV_FAULT_LIMIT register (55h).
/// Sets the PVIN voltage, in volts, when a VIN_OV_FAULT is declared.
/// It supports values from 4 V to 20 V in 0.25-V steps.
/// Uses SLinear11 format with exponent -2.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VinOvFaultLimit(pub SLinear11);

impl VinOvFaultLimit {
    /// Default value from table: 0015h (21d = 5.25V with exponent -2)
    pub const DEFAULT: Self = Self(SLinear11::new_with_raw_value(0xF015));

    /// Create a new VinOvFaultLimit from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new VinOvFaultLimit from a voltage in Volts
    pub fn from_volts(volts: f32) -> Self {
        // VIN_OV_FAULT_LIMIT uses exponent -2 according to datasheet
        // This gives 0.25V resolution (2^-2 = 0.25)
        let mantissa = (volts * 4.0) as i16; // multiply by 2^2
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(-2));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the voltage in Volts
    pub fn to_volts(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for VinOvFaultLimit {
    const ADDRESS: u8 = 0x55;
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

/// VIN_UV_WARN_LIMIT register (58h).
/// Sets the value of the PVIN pin voltage, in volts, that causes the input voltage
/// detector to indicate an input undervoltage warning.
/// Supported values 2.5 V to 15.5 V.
/// Uses SLinear11 format with exponent -2.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VinUvWarnLimit(pub SLinear11);

impl VinUvWarnLimit {
    /// Default value from table: F00Ah (10d = 2.5V with exponent -2)
    pub const DEFAULT: Self = Self(SLinear11::new_with_raw_value(0xF00A));

    /// Create a new VinUvWarnLimit from raw SLinear11 value
    pub const fn from_raw(raw: u16) -> Self {
        Self(SLinear11::new_with_raw_value(raw))
    }

    /// Get the raw SLinear11 value
    pub fn raw_value(&self) -> u16 {
        self.0.raw_value()
    }

    /// Create a new VinUvWarnLimit from a voltage in Volts
    pub fn from_volts(volts: f32) -> Self {
        // VIN_UV_WARN_LIMIT uses exponent -2 according to datasheet
        // This gives 0.25V resolution (2^-2 = 0.25)
        let mantissa = (volts * 4.0) as i16; // multiply by 2^2
        let mut slinear = SLinear11::default();
        slinear.set_exponent(arbitrary_int::i5::new(-2));
        slinear.set_mantissa(arbitrary_int::i11::new(mantissa));
        Self(slinear)
    }

    /// Get the voltage in Volts
    pub fn to_volts(&self) -> f32 {
        f32::from(self.0)
    }
}

impl Register for VinUvWarnLimit {
    const ADDRESS: u8 = 0x58;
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
