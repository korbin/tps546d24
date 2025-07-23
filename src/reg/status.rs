use super::Register;
use arbitrary_int::{u2, u3, u5, u6, u7};
use bitbybit::bitfield;

#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusByte {
    /// A fault or warning not listed in bits 1-7 has occurred
    #[bit(0, r)]
    pub none_of_the_above: bool,
    /// Communications, memory or logic fault has occurred (check STATUS_CML)
    #[bit(1, r)]
    pub cml: bool,
    /// Temperature fault or warning has occurred (check STATUS_TEMPERATURE)
    #[bit(2, r)]
    pub temperature: bool,
    /// Input undervoltage fault has occurred (check STATUS_INPUT)
    #[bit(3, r)]
    pub vin_uv: bool,
    /// Output overcurrent fault has occurred (check STATUS_IOUT)
    #[bit(4, r)]
    pub iout_oc: bool,
    /// Output overvoltage fault has occurred (check STATUS_VOUT)
    #[bit(5, r)]
    pub vout_ov: bool,
    /// Unit is not providing power to output, commanded off or by fault (LIVE status)
    #[bit(6, r)]
    pub off: bool,
    /// Device is busy with a command, unable to respond
    #[bit(7, rw)]
    pub busy: bool,
}

impl Register for StatusByte {
    const ADDRESS: u8 = 0x78;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Two-byte status register providing summary of critical faults.
/// Low byte is identical to STATUS_BYTE (78h).
#[bitfield(u16, debug, default = 0, defmt_fields)]
pub struct StatusWord {
    // Low byte (0-7) - STATUS_BYTE
    /// A fault or warning not listed in bits 1-7 has occurred
    #[bit(0, r)]
    pub none_of_the_above: bool,
    /// Communications, memory or logic fault has occurred (check STATUS_CML)
    #[bit(1, r)]
    pub cml: bool,
    /// Temperature fault or warning has occurred (check STATUS_TEMPERATURE)
    #[bit(2, r)]
    pub temperature: bool,
    /// Input undervoltage fault has occurred (check STATUS_INPUT)
    #[bit(3, r)]
    pub vin_uv: bool,
    /// Output overcurrent fault has occurred (check STATUS_IOUT)
    #[bit(4, r)]
    pub iout_oc: bool,
    /// Output overvoltage fault has occurred (check STATUS_VOUT)
    #[bit(5, r)]
    pub vout_ov: bool,
    /// Unit is not providing power to output, commanded off or by fault (LIVE status)
    #[bit(6, r)]
    pub off: bool,
    /// Device is busy with a command, unable to respond
    #[bit(7, rw)]
    pub busy: bool,
    // High byte (8-15)
    /// Reserved - always 0
    #[bit(8, r)]
    pub reserved_8: bool,
    /// An OTHER fault has occurred (check STATUS_OTHER)
    #[bit(9, r)]
    pub other: bool,
    /// Reserved - always 0 (fans not supported)
    #[bit(10, r)]
    pub fans: bool,
    /// Power good signal status (LIVE status, follows PGOOD pin)
    #[bit(11, r)]
    pub power_good_n: bool,
    /// Manufacturer specific fault occurred (check STATUS_MFR_SPECIFIC)
    #[bit(12, r)]
    pub mfr_specific: bool,
    /// Input voltage/current fault occurred (check STATUS_INPUT)
    #[bit(13, r)]
    pub input: bool,
    /// Output current fault occurred (check STATUS_IOUT)
    #[bit(14, r)]
    pub iout_pout: bool,
    /// Output voltage fault occurred (check STATUS_VOUT)
    #[bit(15, r)]
    pub vout: bool,
}

impl Register for StatusWord {
    const ADDRESS: u8 = 0x79;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(u16::from_le_bytes(data)))
    }
}

#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusInput {
    /// Reserved bits - not supported and always 0
    #[bits(0..=2, r)]
    pub reserved_0_2: u3,
    /// Low VIN fault. VIN has dropped below the minimum operating voltage
    #[bit(3, rw)]
    pub low_vin: bool,
    /// Reserved bit - not supported and always 0
    #[bit(4, r)]
    pub reserved_4: bool,
    /// VIN undervoltage warning. VIN below the undervoltage warning threshold
    #[bit(5, rw)]
    pub vin_uvw: bool,
    /// Reserved bit - not supported and always 0
    #[bit(6, r)]
    pub reserved_6: bool,
    /// VIN overvoltage fault. VIN has exceeded the overvoltage fault threshold
    #[bit(7, rw)]
    pub vin_ovf: bool,
}

impl Register for StatusInput {
    const ADDRESS: u8 = 0x7c;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}
/// Output voltage fault/warning status register.
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusVout {
    /// Reserved - always 0
    #[bits(0..=1, r)]
    pub reserved_0_1: u2,
    /// Turn-on time exceeded maximum limit
    #[bit(2, rw)]
    pub ton_max: bool,
    /// Output voltage hit VOUT_MAX or VOUT_MIN limit
    #[bit(3, rw)]
    pub vout_min_max: bool,
    /// Output undervoltage fault
    #[bit(4, rw)]
    pub vout_uv_fault: bool,
    /// Output undervoltage warning
    #[bit(5, rw)]
    pub vout_uv_warn: bool,
    /// Output overvoltage warning
    #[bit(6, rw)]
    pub vout_ov_warn: bool,
    /// Output overvoltage fault
    #[bit(7, rw)]
    pub vout_ov_fault: bool,
}

impl Register for StatusVout {
    const ADDRESS: u8 = 0x7a;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Output current fault/warning status register.
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusIout {
    /// Reserved - always 0
    #[bits(0..=4, r)]
    pub reserved_0_4: u5,
    /// Output overcurrent warning
    #[bit(5, rw)]
    pub iout_oc_warn: bool,
    /// Reserved - always 0
    #[bit(6, r)]
    pub reserved_6: bool,
    /// Output overcurrent fault
    #[bit(7, rw)]
    pub iout_oc_fault: bool,
}

impl Register for StatusIout {
    const ADDRESS: u8 = 0x7b;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Temperature fault/warning status register.
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusTemperature {
    /// Reserved - always 0
    #[bits(0..=5, r)]
    pub reserved_0_5: u6,
    /// Overtemperature warning
    #[bit(6, rw)]
    pub ot_warn: bool,
    /// Overtemperature fault
    #[bit(7, rw)]
    pub ot_fault: bool,
}

impl Register for StatusTemperature {
    const ADDRESS: u8 = 0x7d;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Communications, memory and logic fault status register.
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusCml {
    /// Reserved - always 0
    #[bit(0, r)]
    pub reserved_0: bool,
    /// Communication fault detected
    #[bit(1, rw)]
    pub comm_fault: bool,
    /// Reserved - always 0
    #[bit(2, r)]
    pub reserved_2: bool,
    /// Processor/logic core fault detected
    #[bit(3, rw)]
    pub processor_fault: bool,
    /// Memory error detected
    #[bit(4, rw)]
    pub memory_fault: bool,
    /// Packet error check failed
    #[bit(5, rw)]
    pub packet_error: bool,
    /// Invalid or unsupported data received
    #[bit(6, rw)]
    pub invalid_data: bool,
    /// Invalid or unsupported command received
    #[bit(7, rw)]
    pub invalid_command: bool,
}

impl Register for StatusCml {
    const ADDRESS: u8 = 0x7e;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Other fault status register.
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusOther {
    /// This device was first to assert SMBALERT
    #[bit(0, rw)]
    pub first_to_alert: bool,
    /// Reserved - always 0
    #[bits(1..=7, r)]
    pub reserved_1_7: u7,
}

impl Register for StatusOther {
    const ADDRESS: u8 = 0x7f;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Manufacturer specific fault status register.
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusMfrSpecific {
    /// Reserved - not supported
    #[bit(0, r)]
    pub reserved_0: bool,
    /// SYNC fault detected
    #[bit(1, rw)]
    pub sync_fault: bool,
    /// Back-channel communication (BCX) fault
    #[bit(2, rw)]
    pub bcx_fault: bool,
    /// RESET_VOUT event occurred
    #[bit(3, rw)]
    pub reset_fault: bool,
    /// Reserved - not supported
    #[bits(4..=5, r)]
    pub reserved_4_5: u2,
    /// Power-on self-check status (LIVE, unlatched)
    /// 0: Self-check complete, 1: Self-check in progress
    #[bit(6, r)]
    pub self_test: bool,
    /// Power-on reset fault detected
    #[bit(7, rw)]
    pub por_fault: bool,
}

impl Register for StatusMfrSpecific {
    const ADDRESS: u8 = 0x80;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// Phase-specific status register (DCh).
/// Provides status information for multi-phase configurations.
#[bitfield(u8, debug, default = 0, defmt_fields)]
pub struct StatusPhase {
    /// Phase shedding active
    /// 0: Normal operation, 1: Phase shedding is active
    #[bit(0, r)]
    pub phase_shed: bool,
    /// Phase added
    /// 0: No phase added, 1: Phase has been added to the stack
    #[bit(1, r)]
    pub phase_add: bool,
    /// Reserved bits
    #[bits(2..=3, r)]
    pub reserved_2_3: u2,
    /// Stack configuration error
    /// 0: No error, 1: Stack configuration error detected
    #[bit(4, r)]
    pub stack_config_error: bool,
    /// Reserved bits
    #[bits(5..=7, r)]
    pub reserved_5_7: u3,
}

impl Register for StatusPhase {
    const ADDRESS: u8 = 0xdc;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}
