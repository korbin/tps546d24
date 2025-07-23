use super::Register;
use arbitrary_int::{u2, u3, u4, u5, u7};
use bitbybit::{bitenum, bitfield};
#[cfg(feature = "defmt")]
use defmt::Format;

/// SYNC direction options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum SyncDirection {
    /// SYNC disabled
    Disabled = 0b00,
    /// Enable SYNC OUT
    SyncOut = 0b01,
    /// Enable SYNC IN
    SyncIn = 0b10,
    /// Enable Auto Detect SYNC
    AutoDetect = 0b11,
}

/// SYNC configuration register (E4h).
/// Configures the SYNC pin behavior.
#[bitfield(u8, debug, default = 0xf0, defmt_fields)]
pub struct SyncConfig {
    /// Not supported. Set to 10000b.
    #[bits(0..=4, rw)]
    pub reserved: u5,
    /// Synchronization edge selection
    /// 0b: Synchronize to falling edge of SYNC
    /// 1b: Synchronize to rising edge of SYNC
    #[bit(5, rw)]
    pub sync_edge: bool,
    /// SYNC direction configuration
    #[bits(6..=7, rw)]
    pub sync_dir: SyncDirection,
}

impl SyncConfig {
    /// Create a new SyncConfig with SYNC disabled
    pub const DISABLED: Self = Self::new_with_raw_value(0x10);

    /// Create a new SyncConfig with SYNC OUT enabled, falling edge
    pub const SYNC_OUT_FALLING: Self = Self::new_with_raw_value(0x50);

    /// Create a new SyncConfig with SYNC OUT enabled, rising edge
    pub const SYNC_OUT_RISING: Self = Self::new_with_raw_value(0x70);

    /// Create a new SyncConfig with SYNC IN enabled, falling edge
    pub const SYNC_IN_FALLING: Self = Self::new_with_raw_value(0x90);

    /// Create a new SyncConfig with SYNC IN enabled, rising edge
    pub const SYNC_IN_RISING: Self = Self::new_with_raw_value(0xb0);

    /// Create a new SyncConfig with Auto Detect SYNC, falling edge
    pub const AUTO_DETECT_FALLING: Self = Self::new_with_raw_value(0xd0);

    /// Create a new SyncConfig with Auto Detect SYNC, rising edge
    pub const AUTO_DETECT_RISING: Self = Self::new_with_raw_value(0xf0);
}

impl Register for SyncConfig {
    const ADDRESS: u8 = 0xe4;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        // Always set reserved bits to 10000b
        let mut value = Self::new_with_raw_value(data[0]);
        value.set_reserved(u5::new(0x10));
        Some(value)
    }
}

/// VDD5 voltage selection options
#[bitenum(u4, exhaustive = false)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum Vdd5Voltage {
    /// 3.9V
    V3_9 = 0x3,
    /// 4.1V
    V4_1 = 0x4,
    /// 4.3V
    V4_3 = 0x5,
    /// 4.5V
    V4_5 = 0x6,
    /// 4.7V
    V4_7 = 0x7,
    /// 4.9V
    V4_9 = 0x8,
    /// 5.1V
    V5_1 = 0x9,
    /// 5.3V
    V5_3 = 0xa,
}

/// Power stage configuration register (B5h).
/// Allows the user to adjust the VDD5 regulator voltage.
#[bitfield(u8, debug, default = 0x70, defmt_fields)]
pub struct PowerStageConfig {
    /// Reserved. Set to 0000b.
    #[bits(0..=3, r)]
    pub reserved: u4,
    /// Selects VDD5 voltage
    #[bits(4..=7, rw)]
    pub sel_vdd5: Option<Vdd5Voltage>,
}

impl Register for PowerStageConfig {
    const ADDRESS: u8 = 0xb5;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// BCX_STOP configuration options
#[bitenum(u4, exhaustive = false)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum BcxStop {
    /// Stand Alone, Single-phase
    StandAlone = 0x0,
    /// One Loop Follower, 2-phase
    TwoPhase = 0x1,
    /// Two Loop Followers, 3-phase
    ThreePhase = 0x2,
    /// Three Loop Followers, 4-phase
    FourPhase = 0x3,
}

/// Stack configuration register (ECh).
/// Configures the multi-phase stack behavior.
#[bitfield(u16, debug, default = 0, defmt_fields)]
pub struct StackConfig {
    /// BCX_STOP configuration
    #[bits(0..=3, rw)]
    pub bcx_stop: Option<BcxStop>,
    /// BCX_Address for Stack Loop Controller. Equal to 0000b.
    #[bits(4..=7, r)]
    pub bcx_start: u4,
    /// Reserved. Equal 0000h.
    #[bits(8..=15, r)]
    pub reserved: u8,
}

impl Register for StackConfig {
    const ADDRESS: u8 = 0xec;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(u16::from_le_bytes(data)))
    }
}

/// PGOOD configuration register (E3h).
/// Provides control of the delays for asserting and releasing Power Good,
/// and masks for which faults/warnings will assert PGOOD low.
#[bitfield(u16, debug, default = 0, defmt_fields)]
pub struct PgoodConfig {
    /// PGOOD Mask for Input Overvoltage Fault
    #[bit(0, rw)]
    pub pgm_inovf: bool,
    /// PGOOD Mask for Input Overvoltage Warning
    #[bit(1, rw)]
    pub pgm_inovw: bool,
    /// PGOOD Mask for Output Overcurrent Fault
    #[bit(2, rw)]
    pub pgm_ocf: bool,
    /// PGOOD Mask for Output Overcurrent Warning
    #[bit(3, rw)]
    pub pgm_ocw: bool,
    /// PGOOD Mask for Output Undervoltage Warning
    #[bit(4, rw)]
    pub pgm_uvw: bool,
    /// PGOOD Mask for Output Undervoltage Fault
    #[bit(5, rw)]
    pub pgm_uvf: bool,
    /// PGOOD Mask for Output Overvoltage Warning
    #[bit(6, rw)]
    pub pgm_ovw: bool,
    /// PGOOD Mask for Output Overvoltage Fault
    #[bit(7, rw)]
    pub pgm_ovf: bool,
    /// Sets Delay from no fault/warning detection to release of PGOOD low
    #[bits(8..=11, rw)]
    pub pgood_on_delay: u4,
    /// Sets Delay from fault/warning detection to assertion of PGOOD low
    #[bits(12..=15, rw)]
    pub pgood_off_delay: u4,
}

impl Register for PgoodConfig {
    const ADDRESS: u8 = 0xe3;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(u16::from_le_bytes(data)))
    }
}

/// Device address register (EFh).
/// The DEVICE_ADDRESS command can be used to program or read-back
/// the device address of digital communication.
#[bitfield(u8, debug, default = 0x24, defmt_fields)]
pub struct DeviceAddress {
    /// PMBus device address
    #[bits(0..=6, rw)]
    pub addr_pmbus: u7,
    /// Not supported. Set to 0.
    #[bit(7, r)]
    pub reserved: bool,
}

impl Register for DeviceAddress {
    const ADDRESS: u8 = 0xef;
    const WIDTH: usize = 1;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        [self.raw_value()]
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(data[0]))
    }
}

/// ADC resolution options
#[bitenum(u2, exhaustive = true)]
#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum AdcResolution {
    /// 12-bit ADC resolution
    Bits12 = 0b00,
    /// 10-bit ADC resolution
    Bits10 = 0b01,
    /// 8-bit ADC resolution
    Bits8 = 0b10,
    /// 6-bit ADC resolution
    Bits6 = 0b11,
}

/// Miscellaneous options register (EDh).
/// Configures various device settings including PEC, reset behavior, and ADC resolution.
#[bitfield(u16, debug, default = 0, defmt_fields)]
pub struct MiscOptions {
    /// ADC Resolution Control
    #[bits(0..=1, rw)]
    pub adc_res: AdcResolution,
    /// Fault Counter behavior
    /// 0b: Fault Counter counts down on PWM cycle without fault
    /// 1b: Fault Counter resets to 0 on PWM cycle without fault
    #[bit(2, rw)]
    pub flt_cnt: bool,
    /// Sets pullup of PGD/RESET_B pin when RESET# = 1b
    /// 0b: Enabled
    /// 1b: Disabled
    #[bit(3, rw)]
    pub pullup_n: bool,
    /// Reserved bits
    #[bits(4..=11, r)]
    reserved: u8,
    /// Sets function of PGD/RESET_B pin
    /// 0b: PGOOD
    /// 1b: RESET#
    #[bit(12, rw)]
    pub reset_n: bool,
    /// VOUT_COMMAND behavior after fault restart
    /// 0b: VOUT_COMMAND unchanged after fault restart
    /// 1b: VOUT_COMMAND changed to VBOOT on Restart from a Fault
    #[bit(13, rw)]
    pub reset_flt: bool,
    /// VOUT_COMMAND behavior after shutdown
    /// 0b: VOUT_COMMAND unchanged after shutdown
    /// 1b: VOUT_COMMAND changed to VBOOT on Control/OPERATION shutdown
    #[bit(14, rw)]
    pub reset_cnt: bool,
    /// Packet Error Checking (PEC) requirement
    /// 0b: PEC Optional
    /// 1b: PEC Required
    #[bit(15, rw)]
    pub pec: bool,
}

impl Register for MiscOptions {
    const ADDRESS: u8 = 0xed;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(u16::from_le_bytes(data)))
    }
}

/// Pin detect override register (EEh).
/// Setting a '1' in each bit will prevent DEFAULT or USER STORE values from overwriting
/// the Pin-Programmed Value associated with that bit.
#[bitfield(u16, debug, default = 0x1f2f, defmt_fields)]
pub struct PinDetectOverride {
    /// VOUT pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used for VOUT commands (COMMAND, SCALE_LOOP, MAX, MIN)
    #[bit(0, rw)]
    pub vout: bool,
    /// FREQ pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used for FREQUENCY_SWITCH
    #[bit(1, rw)]
    pub freq: bool,
    /// IOUT_OC pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used for IOUT_OC_FAULT_LIMIT and IOUT_OC_WARN_LIMIT
    #[bit(2, rw)]
    pub iout_oc: bool,
    /// TON_RISE pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used
    #[bit(3, rw)]
    pub ton_rise: bool,
    /// Reserved bit
    #[bit(4, r)]
    reserved1: bool,
    /// INTERLEAVE pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used
    #[bit(5, rw)]
    pub interleave: bool,
    /// Reserved bits
    #[bits(6..=7, r)]
    reserved2: u2,
    /// ADDRESS pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used
    #[bit(8, rw)]
    pub address: bool,
    /// COMP_CONFIG pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used
    #[bit(9, rw)]
    pub comp_config: bool,
    /// Reserved bit
    #[bit(10, r)]
    reserved3: bool,
    /// SYNC_CONFIG pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used
    #[bit(11, rw)]
    pub sync_config: bool,
    /// STACK_CONFIG pin detect override
    /// 0b: NVM value used
    /// 1b: pin-detected value used
    #[bit(12, rw)]
    pub stack_config: bool,
    /// Reserved bits
    #[bits(13..=15, r)]
    reserved4: u3,
}

impl Register for PinDetectOverride {
    const ADDRESS: u8 = 0xee;
    const WIDTH: usize = 2;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.raw_value().to_le_bytes()
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self::new_with_raw_value(u16::from_le_bytes(data)))
    }
}

/// Compensation configuration register (B1h).
/// Configure the control loop compensation. This is a 5-byte block command.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub struct CompensationConfig {
    raw_data: [u8; 5],
}

impl CompensationConfig {
    /// Create a new CompensationConfig from raw bytes
    pub const fn from_raw(data: [u8; 5]) -> Self {
        Self { raw_data: data }
    }

    /// Get the raw bytes
    pub const fn raw(&self) -> [u8; 5] {
        self.raw_data
    }

    /// Current error transconductance selection (SEL_GMI)
    pub fn sel_gmi(&self) -> u8 {
        self.raw_data[0] & 0b11
    }

    /// Set current error transconductance selection (SEL_GMI)
    pub fn set_sel_gmi(&mut self, value: u8) {
        self.raw_data[0] = (self.raw_data[0] & !0b11) | (value & 0b11);
    }

    /// Voltage error transconductance selection (SEL_GMV)
    pub fn sel_gmv(&self) -> u8 {
        (self.raw_data[0] >> 4) & 0b11
    }

    /// Set voltage error transconductance selection (SEL_GMV)
    pub fn set_sel_gmv(&mut self, value: u8) {
        self.raw_data[0] = (self.raw_data[0] & !(0b11 << 4)) | ((value & 0b11) << 4);
    }

    /// Voltage loop integrating capacitor selection bits 0-1 (SEL_CZV[1:0])
    pub fn sel_czv_low(&self) -> u8 {
        self.raw_data[1] & 0b11
    }

    /// Set voltage loop integrating capacitor selection bits 0-1 (SEL_CZV[1:0])
    pub fn set_sel_czv_low(&mut self, value: u8) {
        self.raw_data[1] = (self.raw_data[1] & !0b11) | (value & 0b11);
    }

    /// Voltage loop mid-band gain resistor selection (SEL_RVV)
    pub fn sel_rvv(&self) -> u8 {
        (self.raw_data[1] >> 2) & 0b111111
    }

    /// Set voltage loop mid-band gain resistor selection (SEL_RVV)
    pub fn set_sel_rvv(&mut self, value: u8) {
        self.raw_data[1] = (self.raw_data[1] & !(0b111111 << 2)) | ((value & 0b111111) << 2);
    }

    /// Reserved bit at byte 2 bit 0
    pub fn reserved_bit(&self) -> bool {
        (self.raw_data[2] & 0b1) != 0
    }

    /// Voltage loop filter capacitor selection (SEL_CPV)
    pub fn sel_cpv(&self) -> u8 {
        (self.raw_data[2] >> 1) & 0b11111
    }

    /// Set voltage loop filter capacitor selection (SEL_CPV)
    pub fn set_sel_cpv(&mut self, value: u8) {
        self.raw_data[2] = (self.raw_data[2] & !(0b11111 << 1)) | ((value & 0b11111) << 1);
    }

    /// Voltage loop integrating capacitor selection bits 2-3 (SEL_CZV[3:2])
    pub fn sel_czv_high(&self) -> u8 {
        (self.raw_data[2] >> 6) & 0b11
    }

    /// Set voltage loop integrating capacitor selection bits 2-3 (SEL_CZV[3:2])
    pub fn set_sel_czv_high(&mut self, value: u8) {
        self.raw_data[2] = (self.raw_data[2] & !(0b11 << 6)) | ((value & 0b11) << 6);
    }

    /// Get complete voltage loop integrating capacitor selection (SEL_CZV[3:0])
    pub fn sel_czv(&self) -> u8 {
        self.sel_czv_low() | (self.sel_czv_high() << 2)
    }

    /// Set complete voltage loop integrating capacitor selection (SEL_CZV[3:0])
    pub fn set_sel_czv(&mut self, value: u8) {
        self.set_sel_czv_low(value & 0b11);
        self.set_sel_czv_high((value >> 2) & 0b11);
    }

    /// Current loop integrating capacitor selection bits 0-1 (SEL_CZI[1:0])
    pub fn sel_czi_low(&self) -> u8 {
        self.raw_data[3] & 0b11
    }

    /// Set current loop integrating capacitor selection bits 0-1 (SEL_CZI[1:0])
    pub fn set_sel_czi_low(&mut self, value: u8) {
        self.raw_data[3] = (self.raw_data[3] & !0b11) | (value & 0b11);
    }

    /// Current loop mid-band gain resistor selection (SEL_RVI)
    pub fn sel_rvi(&self) -> u8 {
        (self.raw_data[3] >> 2) & 0b111111
    }

    /// Set current loop mid-band gain resistor selection (SEL_RVI)
    pub fn set_sel_rvi(&mut self, value: u8) {
        self.raw_data[3] = (self.raw_data[3] & !(0b111111 << 2)) | ((value & 0b111111) << 2);
    }

    /// Current loop integrating capacitor multiplier selection (SEL_CZI_MUL)
    pub fn sel_czi_mul(&self) -> bool {
        (self.raw_data[4] & 0b1) != 0
    }

    /// Set current loop integrating capacitor multiplier selection (SEL_CZI_MUL)
    pub fn set_sel_czi_mul(&mut self, value: bool) {
        if value {
            self.raw_data[4] |= 0b1;
        } else {
            self.raw_data[4] &= !0b1;
        }
    }

    /// Current loop filter capacitor selection (SEL_CPI)
    pub fn sel_cpi(&self) -> u8 {
        (self.raw_data[4] >> 1) & 0b11111
    }

    /// Set current loop filter capacitor selection (SEL_CPI)
    pub fn set_sel_cpi(&mut self, value: u8) {
        self.raw_data[4] = (self.raw_data[4] & !(0b11111 << 1)) | ((value & 0b11111) << 1);
    }

    /// Current loop integrating capacitor selection bits 2-3 (SEL_CZI[3:2])
    pub fn sel_czi_high(&self) -> u8 {
        (self.raw_data[4] >> 6) & 0b11
    }

    /// Set current loop integrating capacitor selection bits 2-3 (SEL_CZI[3:2])
    pub fn set_sel_czi_high(&mut self, value: u8) {
        self.raw_data[4] = (self.raw_data[4] & !(0b11 << 6)) | ((value & 0b11) << 6);
    }

    /// Get complete current loop integrating capacitor selection (SEL_CZI[3:0])
    pub fn sel_czi(&self) -> u8 {
        self.sel_czi_low() | (self.sel_czi_high() << 2)
    }

    /// Set complete current loop integrating capacitor selection (SEL_CZI[3:0])
    pub fn set_sel_czi(&mut self, value: u8) {
        self.set_sel_czi_low(value & 0b11);
        self.set_sel_czi_high((value >> 2) & 0b11);
    }
}

impl Default for CompensationConfig {
    fn default() -> Self {
        Self {
            raw_data: [0x22, 0x18, 0xc2, 0x1d, 0x06],
        }
    }
}

impl Register for CompensationConfig {
    const ADDRESS: u8 = 0xb1;
    const WIDTH: usize = 5;

    fn to_i2c(&self) -> [u8; Self::WIDTH] {
        self.raw_data
    }

    fn from_i2c(data: [u8; Self::WIDTH]) -> Option<Self> {
        Some(Self { raw_data: data })
    }
}
