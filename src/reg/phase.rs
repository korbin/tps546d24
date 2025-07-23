use super::Register;
use arbitrary_int::u4;
use bitbybit::bitfield;
#[cfg(feature = "defmt")]
use defmt::Format;

/// Phase selection for multi-phase configurations.
/// Used with the PHASE (04h) command to direct PMBus communication to specific devices in a stack.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum Phase {
    /// All phases (FFh) - Commands are directed to all phases in the stack (default)
    AllPhases,
    /// Phase 1 (00h) - Loop controller device (GOSNS/FLWR connected to ground)
    Phase1,
    /// Phase 2 (01h) - First loop follower device
    Phase2,
    /// Phase 3 (02h) - Second loop follower device  
    Phase3,
    /// Phase 4 (03h) - Third loop follower device
    Phase4,
}

impl Phase {
    pub const DEFAULT: Self = Self::AllPhases;

    pub fn value(&self) -> u8 {
        match self {
            Phase::AllPhases => 0xFF,
            Phase::Phase1 => 0x00,
            Phase::Phase2 => 0x01,
            Phase::Phase3 => 0x02,
            Phase::Phase4 => 0x03,
        }
    }

    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0xFF => Some(Phase::AllPhases),
            0x00 => Some(Phase::Phase1),
            0x01 => Some(Phase::Phase2),
            0x02 => Some(Phase::Phase3),
            0x03 => Some(Phase::Phase4),
            _ => None,
        }
    }
}

impl Register for Phase {
    const ADDRESS: u8 = 0x04;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Phase::from_u8(data[0]).unwrap_or(Phase::AllPhases))
    }
}
#[bitfield(u16, debug, default = 0x0020, defmt_fields)]
pub struct Interleave {
    /// Order within the group. Each value of ORDER adds a phase shift equal to 360° / NUM_GROUP.
    /// Set to value 0h to NUM_GROUP - 1.
    #[bits(0..=3, rw)]
    pub order: u4,
    /// Number in Group, sets the number of phases positions and the phase shift for each value of ORDER.
    /// Set to value 1h to 4h.
    #[bits(4..=7, rw)]
    pub num_group: u4,
    /// Group ID Number. Set to 0h to Fh.
    #[bits(8..=11, rw)]
    pub groupid: u4,
    /// Reserved bits (always 0)
    #[bits(12..=15, r)]
    pub reserved: u4,
}

impl Interleave {
    // Common configurations for multi-phase operation
    pub const STANDALONE: Self = Self::new_with_raw_value(0x0010); // 1 device, order 0, phase 0°

    // 2-phase configurations
    pub const DUAL_PHASE_0: Self = Self::new_with_raw_value(0x0020); // 2 devices, order 0, phase 0°
    pub const DUAL_PHASE_180: Self = Self::new_with_raw_value(0x0021); // 2 devices, order 1, phase 180°

    // 3-phase configurations
    pub const TRIPLE_PHASE_0: Self = Self::new_with_raw_value(0x0030); // 3 devices, order 0, phase 0°
    pub const TRIPLE_PHASE_120: Self = Self::new_with_raw_value(0x0031); // 3 devices, order 1, phase 120°
    pub const TRIPLE_PHASE_240: Self = Self::new_with_raw_value(0x0032); // 3 devices, order 2, phase 240°

    // 4-phase configurations
    pub const QUAD_PHASE_0: Self = Self::new_with_raw_value(0x0040); // 4 devices, order 0, phase 0°
    pub const QUAD_PHASE_90: Self = Self::new_with_raw_value(0x0041); // 4 devices, order 1, phase 90°
    pub const QUAD_PHASE_180: Self = Self::new_with_raw_value(0x0042); // 4 devices, order 2, phase 180°
    pub const QUAD_PHASE_270: Self = Self::new_with_raw_value(0x0043); // 4 devices, order 3, phase 270°

    /// Calculate phase shift in degrees based on num_group and order
    pub fn phase_shift_degrees(&self) -> u16 {
        let num_group = self.num_group();
        let order = self.order();

        if num_group.value() > 0 && order < num_group {
            (360 * order.value() as u16) / num_group.value() as u16
        } else {
            0
        }
    }
}

impl Register for Interleave {
    const ADDRESS: u8 = 0x37;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(u16::from_le_bytes(data)))
    }
}
