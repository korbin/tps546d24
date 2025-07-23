use super::{Register, SLinear11};
use arbitrary_int::u4;
use bitbybit::bitfield;
#[cfg(feature = "defmt")]
use defmt::Format;

/// Input voltage reading register (88h).
/// Returns the input voltage in SLinear11 format.
/// Supported range: 0-24V.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct ReadVin(pub SLinear11);

impl ReadVin {
    /// Convert to voltage in volts
    pub fn to_volts(&self) -> f32 {
        self.0.into()
    }
}

impl core::ops::Deref for ReadVin {
    type Target = SLinear11;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Register for ReadVin {
    const ADDRESS: u8 = 0x88;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(ReadVin(SLinear11::new_with_raw_value(u16::from_le_bytes(
            data,
        ))))
    }
}

/// Output voltage reading register (8Bh).
/// Returns the output voltage in ULINEAR16 format per VOUT_MODE.
/// Supported range: 0-6.0V.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct ReadVout(pub u16);

impl ReadVout {
    /// Get the raw ULINEAR16 value
    pub fn raw_value(&self) -> u16 {
        self.0
    }
}

impl Register for ReadVout {
    const ADDRESS: u8 = 0x8B;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(ReadVout(u16::from_le_bytes(data)))
    }
}

/// Output current reading register (8Ch).
/// Returns the output current in SLinear11 format.
/// Supported range: -15A to 90A per phase.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct ReadIout(pub SLinear11);

impl ReadIout {
    /// Convert to current in amperes
    pub fn to_amperes(&self) -> f32 {
        self.0.into()
    }
}

impl core::ops::Deref for ReadIout {
    type Target = SLinear11;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Register for ReadIout {
    const ADDRESS: u8 = 0x8C;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(ReadIout(SLinear11::new_with_raw_value(u16::from_le_bytes(
            data,
        ))))
    }
}

/// Temperature reading register (8Dh).
/// Returns the maximum power stage temperature in SLinear11 format.
/// Supported range: -40°C to 175°C.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct ReadTemperature(pub SLinear11);

impl ReadTemperature {
    /// Convert to temperature in degrees Celsius
    pub fn to_celsius(&self) -> f32 {
        self.0.into()
    }
}

impl core::ops::Deref for ReadTemperature {
    type Target = SLinear11;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Register for ReadTemperature {
    const ADDRESS: u8 = 0x8D;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(ReadTemperature(SLinear11::new_with_raw_value(
            u16::from_le_bytes(data),
        )))
    }
}

/// IC device identification register (ADh).
/// Returns the device type/part number as a 6-byte block.
///
/// For TPS546D24S, the expected values are:
/// - Byte 0 (7:0) = 0x54
/// - Byte 1 (15:8) = 0x49
/// - Byte 2 (23:16) = 0x54
/// - Byte 3 (31:24) = 0x6B
/// - Byte 4 (39:32) = 0x24
/// - Byte 5 (47:40) = 0x62
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct IcDeviceId(pub [u8; 6]);

impl IcDeviceId {
    pub const TPS546D24: [u8; 6] = [0x54, 0x49, 0x54, 0x6D, 0x24, 0x41];
    pub const TPS546D24S: [u8; 6] = [0x54, 0x49, 0x54, 0x6D, 0x24, 0x62];
    pub const DEFAULT: Self = Self([0x54, 0x49, 0x54, 0x6D, 0x24, 0x62]);

    /// Check if this device ID matches the expected TPS546D24S ID
    pub fn is_tps546d24s(&self) -> bool {
        self.0 == Self::TPS546D24S
    }

    /// Check if this device ID matches the expected TPS546D24S ID
    pub fn is_tps546d24(&self) -> bool {
        self.0 == Self::TPS546D24
    }

    /// Check if this device ID matches the expected TPS546D24S ID
    pub fn is_valid(&self) -> bool {
        self.is_tps546d24() || self.is_tps546d24s()
    }
}

impl Register for IcDeviceId {
    const ADDRESS: u8 = 0xAD;
    const WIDTH: usize = 6;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(IcDeviceId(data))
    }
}

/// IC device revision register (AEh).
/// Returns the device revision as a 2-byte block.
///
/// - Byte 0 (7:0) = Minor revision number
/// - Byte 1 (15:8) = Major revision number
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct IcDeviceRev(pub [u8; 2]);

impl IcDeviceRev {
    pub const DEFAULT: Self = Self([0x00, 0x41]);

    /// Get the major revision number (byte 1)
    pub fn major(&self) -> u8 {
        self.0[1]
    }

    /// Get the minor revision number (byte 0)
    pub fn minor(&self) -> u8 {
        self.0[0]
    }

    /// Get the revision as a tuple (major, minor)
    pub fn as_tuple(&self) -> (u8, u8) {
        (self.major(), self.minor())
    }
}

impl Register for IcDeviceRev {
    const ADDRESS: u8 = 0xAE;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(IcDeviceRev(data))
    }
}

/// PMBus revision register (98h).
/// Reports the revision of the PMBus specification to which the device is compliant.
#[bitfield(u8, debug, default = 0x33, defmt_fields)]
pub struct PmbusRevision {
    /// Part II revision (PMBus specification Part II compliance)
    /// 0011b: Compliant to PMBus Rev 1.3, Part 2
    #[bits(0..=3, r)]
    pub part_ii: u4,
    /// Part I revision (PMBus specification Part I compliance)
    /// 0011b: Compliant to PMBus Rev 1.3, Part 1
    #[bits(4..=7, r)]
    pub part_i: u4,
}

impl PmbusRevision {
    /// Check if the device is compliant with PMBus 1.3
    pub fn is_pmbus_1_3(&self) -> bool {
        self.part_i().value() == 0x3 && self.part_ii().value() == 0x3
    }

    /// Get the PMBus revision as a human-readable string
    pub fn revision_str(&self) -> &'static str {
        match (self.part_i().value(), self.part_ii().value()) {
            (0x3, 0x3) => "PMBus 1.3",
            (0x2, 0x2) => "PMBus 1.2",
            (0x1, 0x1) => "PMBus 1.1",
            (0x0, 0x0) => "PMBus 1.0",
            _ => "Unknown",
        }
    }
}

impl Register for PmbusRevision {
    const ADDRESS: u8 = 0x98;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}
