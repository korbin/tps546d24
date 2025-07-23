use super::Register;
use arbitrary_int::{u3, u6};
use bitbybit::{bitenum, bitfield};
#[cfg(feature = "defmt")]
use defmt::Format;

/// Manufacturer ID register (99h).
/// Returns the manufacturer's ID as a 3-byte block.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct MfrId(pub [u8; 3]);

impl MfrId {
    pub const DEFAULT: Self = Self([0x00, 0x00, 0x00]);

    /// Convert to a string if the bytes are valid ASCII
    pub fn as_str(&self) -> Option<&str> {
        core::str::from_utf8(&self.0).ok()
    }
}

impl Register for MfrId {
    const ADDRESS: u8 = 0x99;
    const WIDTH: usize = 3;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(MfrId(data))
    }
}

/// Manufacturer model register (9Ah).
/// Returns the manufacturer's model information as a 3-byte block.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct MfrModel(pub [u8; 3]);

impl MfrModel {
    pub const DEFAULT: Self = Self([0x00, 0x00, 0x00]);

    /// Convert to a string if the bytes are valid ASCII
    pub fn as_str(&self) -> Option<&str> {
        core::str::from_utf8(&self.0).ok()
    }
}

impl Register for MfrModel {
    const ADDRESS: u8 = 0x9A;
    const WIDTH: usize = 3;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(MfrModel(data))
    }
}

/// Manufacturer revision register (9Bh).
/// Returns the manufacturer's revision number as a 3-byte block.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct MfrRevision(pub [u8; 3]);

impl MfrRevision {
    pub const DEFAULT: Self = Self([0x00, 0x00, 0x00]);

    /// Convert to a string if the bytes are valid ASCII
    pub fn as_str(&self) -> Option<&str> {
        core::str::from_utf8(&self.0).ok()
    }
}

impl Register for MfrRevision {
    const ADDRESS: u8 = 0x9B;
    const WIDTH: usize = 3;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(MfrRevision(data))
    }
}

/// Manufacturer serial number register (9Eh).
/// Returns the manufacturer's serial number as a 3-byte block.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct MfrSerial(pub [u8; 3]);

impl MfrSerial {
    pub const DEFAULT: Self = Self([0x00, 0x00, 0x00]);

    /// Convert to a string if the bytes are valid ASCII
    pub fn as_str(&self) -> Option<&str> {
        core::str::from_utf8(&self.0).ok()
    }
}

impl Register for MfrSerial {
    const ADDRESS: u8 = 0x9E;
    const WIDTH: usize = 3;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(MfrSerial(data))
    }
}

/// Telemetry priority options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum TelemetryPriority {
    /// Priority A
    A = 0b00,
    /// Priority B
    B = 0b01,
    /// Priority C
    C = 0b10,
    /// Disabled
    Disabled = 0b11,
}

/// Telemetry configuration register (D0h).
/// Configure the priority and averaging for each channel of the internal telemetry system.
/// This is a 6-byte block command.
#[bitfield(u64, debug, default = 0x030303030300, defmt_fields)]
pub struct TelemetryConfig {
    /// Reserved bits (must be zero)
    #[bits(32..=47, r)]
    reserved_high: u16,
    /// Assign priority to input voltage telemetry (A, B, C, or Disable)
    #[bits(30..=31, rw)]
    pub rd_vi_pri: TelemetryPriority,
    /// READ_VIN Rolling average of 2^N samples (0-63)
    #[bits(24..=29, rw)]
    pub rd_vi_avg: u6,
    /// Assign priority to temperature telemetry (A, B, or C)
    #[bits(22..=23, rw)]
    pub rd_tmp_pri: TelemetryPriority,
    /// Reserved bits
    #[bits(19..=21, r)]
    reserved_mid: u3,
    /// READ_TEMPERATURE_1 Rolling average of 2^N samples (0-7)
    #[bits(16..=18, rw)]
    pub rd_tmp_avg: u3,
    /// Assign priority to output current telemetry (A, B, C, or Disable)
    #[bits(14..=15, rw)]
    pub rd_io_pri: TelemetryPriority,
    /// Reserved bits
    #[bits(11..=13, r)]
    reserved_low2: u3,
    /// READ_IOUT Rolling average of 2^N samples (0-7)
    #[bits(8..=10, rw)]
    pub rd_io_avg: u3,
    /// Assign priority to output voltage telemetry (A, B, C, or Disable)
    #[bits(6..=7, rw)]
    pub rd_vo_pri: TelemetryPriority,
    /// Reserved bits
    #[bits(3..=5, r)]
    reserved_low1: u3,
    /// READ_VOUT Rolling average of 2^N samples (0-7)
    #[bits(0..=2, rw)]
    pub rd_vo_avg: u3,
}

impl Register for TelemetryConfig {
    const ADDRESS: u8 = 0xD0;
    const WIDTH: usize = 6;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        let value = self.raw_value();
        [
            (value & 0xFF) as u8,
            ((value >> 8) & 0xFF) as u8,
            ((value >> 16) & 0xFF) as u8,
            ((value >> 24) & 0xFF) as u8,
            ((value >> 32) & 0xFF) as u8,
            ((value >> 40) & 0xFF) as u8,
        ]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        let value = (data[0] as u64)
            | ((data[1] as u64) << 8)
            | ((data[2] as u64) << 16)
            | ((data[3] as u64) << 24)
            | ((data[4] as u64) << 32)
            | ((data[5] as u64) << 40);
        Some(Self::new_with_raw_value(value))
    }
}

/// NVM checksum register (F0h).
/// Reports the CRC-16 (polynomial 0x8005) checksum for the current NVM settings.
/// This is a read-only register.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct NvmChecksum(pub u16);

impl NvmChecksum {
    pub const DEFAULT: Self = Self(0xE9E0);

    /// Get the CRC-16 checksum value
    pub const fn checksum(&self) -> u16 {
        self.0
    }
}

impl Register for NvmChecksum {
    const ADDRESS: u8 = 0xF0;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.0.to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self(u16::from_le_bytes(data)))
    }
}
