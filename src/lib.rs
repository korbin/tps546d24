#![no_std]
#![feature(generic_const_exprs)]
#![allow(incomplete_features)]
#[cfg(all(feature = "blocking", feature = "async"))]
compile_error!("feature \"blocking\" and feature \"async\" cannot be enabled at the same time");
use arbitrary_int::i5;
#[cfg(feature = "defmt")]
use defmt::*;
#[cfg(feature = "blocking")]
use embedded_hal::i2c::I2c;
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c;

pub mod reg;

pub(crate) use reg::*;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum Error<E> {
    /// I2C bus error
    I2c(E),
    /// Invalid input data
    InvalidInput,
    /// Invalid data received from device
    InvalidData,
}

impl<E> From<E> for Error<E> {
    fn from(error: E) -> Self {
        Error::I2c(error)
    }
}

#[allow(dead_code)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum Reg {
    // Standard PMBus Commands
    OPERATION = 0x01,
    ON_OFF_CONFIG = 0x02,
    CLEAR_FAULTS = 0x03,
    PHASE = 0x04,
    WRITE_PROTECT = 0x10,
    STORE_USER_ALL = 0x15,
    RESTORE_USER_ALL = 0x16,
    CAPABILITY = 0x19,
    SMBALERT_MASK = 0x1b,
    VOUT_MODE = 0x20,
    VOUT_COMMAND = 0x21,
    VOUT_TRIM = 0x22,
    VOUT_MAX = 0x24,
    VOUT_MARGIN_HIGH = 0x25,
    VOUT_MARGIN_LOW = 0x26,
    VOUT_TRANSITION_RATE = 0x27,
    VOUT_SCALE_LOOP = 0x29,
    VOUT_MIN = 0x2b,
    FREQUENCY_SWITCH = 0x33,
    VIN_ON = 0x35,
    VIN_OFF = 0x36,
    INTERLEAVE = 0x37,
    IOUT_CAL_GAIN = 0x38,
    IOUT_CAL_OFFSET = 0x39,
    VOUT_OV_FAULT_LIMIT = 0x40,
    VOUT_OV_FAULT_RESPONSE = 0x41,
    VOUT_OV_WARN_LIMIT = 0x42,
    VOUT_UV_WARN_LIMIT = 0x43,
    VOUT_UV_FAULT_LIMIT = 0x44,
    VOUT_UV_FAULT_RESPONSE = 0x45,
    IOUT_OC_FAULT_LIMIT = 0x46,
    IOUT_OC_FAULT_RESPONSE = 0x47,
    IOUT_OC_WARN_LIMIT = 0x4a,
    OT_FAULT_LIMIT = 0x4f,
    OT_FAULT_RESPONSE = 0x50,
    OT_WARN_LIMIT = 0x51,
    VIN_OV_FAULT_LIMIT = 0x55,
    VIN_OV_FAULT_RESPONSE = 0x56,
    VIN_UV_WARN_LIMIT = 0x58,
    TON_DELAY = 0x60,
    TON_RISE = 0x61,
    TON_MAX_FAULT_LIMIT = 0x62,
    TON_MAX_FAULT_RESPONSE = 0x63,
    TOFF_DELAY = 0x64,
    TOFF_FALL = 0x65,

    // Status Registers
    STATUS_BYTE = 0x78,
    STATUS_WORD = 0x79,
    STATUS_VOUT = 0x7a,
    STATUS_IOUT = 0x7b,
    STATUS_INPUT = 0x7c,
    STATUS_TEMPERATURE = 0x7d,
    STATUS_CML = 0x7e,
    STATUS_OTHER = 0x7f,
    STATUS_MFR_SPECIFIC = 0x80,
    STATUS_PHASE = 0xdc,

    // Read Registers
    READ_VIN = 0x88,
    READ_VOUT = 0x8b,
    READ_IOUT = 0x8c,
    READ_TEMPERATURE_1 = 0x8d,

    // Identification Registers
    PMBUS_REVISION = 0x98,
    MFR_ID = 0x99,
    MFR_MODEL = 0x9a,
    MFR_REVISION = 0x9b,
    MFR_SERIAL = 0x9e,
    IC_DEVICE_ID = 0xad,
    IC_DEVICE_REV = 0xae,

    // User Data Registers
    USER_DATA_01 = 0xb1, // COMPENSATION_CONFIG
    USER_DATA_05 = 0xb5, // POWER_STAGE_CONFIG

    // Manufacturer Specific Registers
    MFR_SPECIFIC_00 = 0xd0, // TELEMETRY_CONFIG
    MFR_SPECIFIC_10 = 0xda, // READ_ALL
    MFR_SPECIFIC_11 = 0xdb, // STATUS_ALL
    MFR_SPECIFIC_20 = 0xe4, // SYNC_CONFIG
    MFR_SPECIFIC_28 = 0xec, // STACK_CONFIG
    MFR_SPECIFIC_29 = 0xed, // MISC_OPTIONS
    MFR_SPECIFIC_30 = 0xee, // PIN_DETECT_OVERRIDE
    MFR_SPECIFIC_31 = 0xef, // DEVICE_ADDRESS
    MFR_SPECIFIC_32 = 0xf0, // NVM_CHECKSUM
    MFR_SPECIFIC_33 = 0xf1, // SIMULATE_FAULT
    MFR_SPECIFIC_42 = 0xfa, // PASSKEY
    MFR_SPECIFIC_43 = 0xfb, // EXT_WRITE_PROTECT
    MFR_SPECIFIC_44 = 0xfc, // FUSION_ID0
    MFR_SPECIFIC_45 = 0xfd, // FUSION_ID1
}

impl Reg {
    #[inline(always)]
    pub fn addr(self) -> u8 {
        self as u8
    }
}

impl From<Reg> for u8 {
    fn from(r: Reg) -> u8 {
        r as u8
    }
}

#[maybe_async_cfg2::maybe(sync(feature = "blocking", keep_self), async(feature = "async"))]
pub struct TPS546D24<I2C> {
    i2c: I2C,
    address: u8,
    /// Cached VOUT_MODE value to avoid unnecessary reads
    vout_mode_cache: Option<VoutMode>,
}

#[maybe_async_cfg2::maybe(sync(feature = "blocking", keep_self), async(feature = "async",))]
impl<I2C, E> TPS546D24<I2C>
where
    I2C: I2c<Error = E>,
{
    /// Default I2C address
    pub const DEFAULT_ADDRESS: u8 = 0x24;

    /// Add a new driver for a TPS546D24 chip found on the I2C bus at the default address
    #[inline(always)]
    pub async fn new(i2c: I2C) -> Result<Self, Error<E>> {
        Self::new_with_address(i2c, Self::DEFAULT_ADDRESS).await
    }

    /// Add a new driver for a TPS546D24 chip found on the I2C bus at the specified address
    #[inline(always)]
    pub async fn new_with_address(i2c: I2C, address: u8) -> Result<Self, Error<E>> {
        let tps546d24 = Self {
            i2c,
            address,
            vout_mode_cache: None,
        };
        Ok(tps546d24)
    }

    #[inline(always)]
    pub fn release(self) -> I2C {
        self.i2c
    }

    /// Write a single byte to a register
    #[inline(always)]
    async fn write_byte<R: Into<u8>>(&mut self, reg: R, value: u8) -> Result<(), Error<E>> {
        self.i2c
            .write(self.address, &[reg.into(), value])
            .await
            .map_err(Error::I2c)
    }

    /// Write a word (2 bytes) to a register
    #[inline(always)]
    async fn write_word<R: Into<u8>>(&mut self, reg: R, value: u16) -> Result<(), Error<E>> {
        let bytes = value.to_le_bytes();
        self.i2c
            .write(self.address, &[reg.into(), bytes[0], bytes[1]])
            .await
            .map_err(Error::I2c)
    }

    /// Write a block of data to a register
    #[inline(always)]
    pub async fn write_block<R: Into<u8>>(&mut self, reg: R, data: &[u8]) -> Result<(), Error<E>> {
        let mut buffer = [0u8; 17]; // Max block size is 16 + length byte
        buffer[0] = reg.into();
        buffer[1] = data.len() as u8;
        buffer[2..2 + data.len()].copy_from_slice(data);
        self.i2c
            .write(self.address, &buffer[..2 + data.len()])
            .await
            .map_err(Error::I2c)
    }

    /// Write a register value using the Register trait
    #[inline(always)]
    async fn write_register<R: Register>(&mut self, reg: &R) -> Result<(), Error<E>>
    where
        [(); R::WIDTH]:,
    {
        let data = R::to_i2c(reg);
        let mut buffer = [0u8; 17]; // Max size for register address + data
        buffer[0] = R::ADDRESS;
        buffer[1..1 + R::WIDTH].copy_from_slice(&data);
        self.i2c
            .write(self.address, &buffer[..1 + R::WIDTH])
            .await
            .map_err(Error::I2c)
    }

    /// Write a block register value using the Register trait
    /// This is for PMBus block writes where the first byte after the command is the length
    #[inline(always)]
    async fn write_register_block<R: Register>(&mut self, reg: &R) -> Result<(), Error<E>>
    where
        [(); R::WIDTH + 2]:, // +2 for command and length bytes
    {
        let data = R::to_i2c(reg);
        let mut buffer = [0u8; R::WIDTH + 2];
        buffer[0] = R::ADDRESS;
        buffer[1] = R::WIDTH as u8; // Length byte
        buffer[2..2 + R::WIDTH].copy_from_slice(&data);
        self.i2c
            .write(self.address, &buffer)
            .await
            .map_err(Error::I2c)
    }

    /// Read a register value using the Register trait
    #[inline(always)]
    async fn read_register<R: Register>(&mut self) -> Result<R, Error<E>>
    where
        [(); R::WIDTH]:,
    {
        let mut data = [0u8; R::WIDTH];
        self.i2c
            .write_read(self.address, &[R::ADDRESS], &mut data)
            .await
            .map_err(Error::I2c)?;
        R::from_i2c(data).ok_or(Error::InvalidInput)
    }

    /// Read a block register value using the Register trait
    /// This is for PMBus block reads where the first byte is the length
    #[inline(always)]
    async fn read_register_block<R: Register>(&mut self) -> Result<R, Error<E>>
    where
        [(); R::WIDTH + 1]:,
    {
        let mut temp = [0u8; R::WIDTH + 1]; // +1 for length byte
        self.i2c
            .write_read(self.address, &[R::ADDRESS], &mut temp)
            .await
            .map_err(Error::I2c)?;

        // Check that the length byte matches expected width
        if temp[0] as usize != R::WIDTH {
            return Err(Error::InvalidData);
        }

        let mut data = [0u8; R::WIDTH];
        data.copy_from_slice(&temp[1..R::WIDTH + 1]);
        R::from_i2c(data).ok_or(Error::InvalidInput)
    }

    /// Read a single byte from a register
    #[inline(always)]
    pub async fn read_byte<R: Into<u8>>(&mut self, reg: R) -> Result<u8, Error<E>> {
        let mut buffer = [0u8];
        self.i2c
            .write_read(self.address, &[reg.into()], &mut buffer)
            .await
            .map_err(Error::I2c)?;
        Ok(buffer[0])
    }

    /// Read a word (2 bytes) from a register
    #[inline(always)]
    pub async fn read_word<R: Into<u8>>(&mut self, reg: R) -> Result<u16, Error<E>> {
        let mut buffer = [0u8; 2];
        self.i2c
            .write_read(self.address, &[reg.into()], &mut buffer)
            .await
            .map_err(Error::I2c)?;
        Ok(u16::from_le_bytes(buffer))
    }

    /// Read a block of data from a register
    #[inline(always)]
    pub async fn read_block<R: Into<u8>>(
        &mut self,
        reg: R,
        buffer: &mut [u8],
    ) -> Result<usize, Error<E>> {
        let mut temp = [0u8; 17]; // Max block size is 16 + length byte
        self.i2c
            .write_read(self.address, &[reg.into()], &mut temp)
            .await
            .map_err(Error::I2c)?;
        let len = temp[0] as usize;
        let actual_len = len.min(buffer.len());
        buffer[..actual_len].copy_from_slice(&temp[1..1 + actual_len]);
        Ok(actual_len)
    }

    // Operation Commands
    pub async fn set_operation(&mut self, mode: Operation) -> Result<(), Error<E>> {
        self.write_register(&mode).await
    }

    pub async fn operation(&mut self) -> Result<Operation, Error<E>> {
        self.read_register::<Operation>().await
    }

    pub async fn set_on_off_config(&mut self, config: OnOffConfig) -> Result<(), Error<E>> {
        self.write_register(&config).await
    }

    pub async fn on_off_config(&mut self) -> Result<OnOffConfig, Error<E>> {
        self.read_register::<OnOffConfig>().await
    }

    pub async fn clear_faults(&mut self) -> Result<(), Error<E>> {
        self.i2c
            .write(self.address, &[Reg::CLEAR_FAULTS.into()])
            .await
            .map_err(Error::I2c)
    }

    pub async fn set_phase(&mut self, phase: Phase) -> Result<(), Error<E>> {
        self.write_register(&phase).await
    }

    pub async fn phase(&mut self) -> Result<Phase, Error<E>> {
        self.read_register::<Phase>().await
    }

    // Voltage Commands
    /// Set output voltage command (21h).
    /// Sets the target output voltage in millivolts.
    /// Automatically updates VOUT_MODE if a different exponent is needed.
    pub async fn set_vout_command(&mut self, voltage_mv: u16) -> Result<(), Error<E>> {
        // Calculate the best exponent for this voltage
        let required_exponent = VoutCommand::calculate_exponent(voltage_mv as u32);

        // Get current VOUT_MODE (from cache or device)
        let current_mode = self.vout_mode().await?;
        let current_exponent = current_mode.exponent().value() as i8;

        // Check if we need to update VOUT_MODE
        if current_exponent != required_exponent {
            // Create new VOUT_MODE with the required exponent
            let mut new_mode = current_mode.clone();
            new_mode.set_exponent(i5::from_i8(required_exponent));

            self.set_vout_mode(new_mode).await?;
        }

        // Create and write VOUT_COMMAND with the appropriate mantissa
        let vout_cmd = VoutCommand::from_millivolts(voltage_mv as u32, required_exponent);
        self.write_register(&vout_cmd).await
    }

    /// Read output voltage command (21h).
    /// Returns the current output voltage target in millivolts.
    pub async fn vout_command(&mut self) -> Result<u16, Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Read VOUT_COMMAND register
        let vout_cmd = self.read_register::<VoutCommand>().await?;

        // Convert to millivolts using the exponent
        Ok(vout_cmd.to_millivolts(exponent) as u16)
    }

    pub async fn set_vout_mode(&mut self, mode: VoutMode) -> Result<(), Error<E>> {
        self.write_register(&mode).await?;
        // Update cache after successful write
        self.vout_mode_cache = Some(mode);
        Ok(())
    }

    pub async fn vout_mode(&mut self) -> Result<VoutMode, Error<E>> {
        // Return cached value if available
        if let Some(cached) = self.vout_mode_cache {
            return Ok(cached);
        }
        // Otherwise read from device and cache
        let mode = self.read_register::<VoutMode>().await?;
        self.vout_mode_cache = Some(mode);
        Ok(mode)
    }

    /// Set output voltage maximum limit (24h).
    /// Sets an upper limit on the output voltage in millivolts.
    pub async fn set_vout_max(&mut self, voltage_mv: u16) -> Result<(), Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value();

        // Create and write VOUT_MAX with the appropriate mantissa
        let vout_max = VoutMax::from_millivolts(voltage_mv as u32, exponent);
        self.write_register(&vout_max).await
    }

    /// Read output voltage maximum limit (24h).
    /// Returns the maximum voltage limit in millivolts.
    pub async fn vout_max(&mut self) -> Result<u16, Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Read VOUT_MAX register
        let vout_max = self.read_register::<VoutMax>().await?;

        // Convert to millivolts using the exponent
        Ok(vout_max.to_millivolts(exponent) as u16)
    }

    /// Set output voltage minimum limit (2Bh).
    /// Sets a lower limit on the output voltage in millivolts.
    pub async fn set_vout_min(&mut self, voltage_mv: u16) -> Result<(), Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Create and write VOUT_MIN with the appropriate mantissa
        let vout_min = VoutMin::from_millivolts(voltage_mv as u32, exponent);
        self.write_register(&vout_min).await
    }

    /// Read output voltage minimum limit (2Bh).
    /// Returns the minimum voltage limit in millivolts.
    pub async fn vout_min(&mut self) -> Result<u16, Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Read VOUT_MIN register
        let vout_min = self.read_register::<VoutMin>().await?;

        // Convert to millivolts using the exponent
        Ok(vout_min.to_millivolts(exponent) as u16)
    }

    /// Set output voltage trim offset (22h).
    /// Applies a fixed offset voltage in millivolts to the output voltage command value.
    pub async fn set_vout_trim(&mut self, offset_mv: i16) -> Result<(), Error<E>> {
        let vout_trim = VoutTrim::from_millivolts(offset_mv as i32);
        self.write_register(&vout_trim).await
    }

    /// Read output voltage trim offset (22h).
    /// Returns the voltage offset in millivolts.
    pub async fn vout_trim(&mut self) -> Result<i16, Error<E>> {
        let vout_trim = self.read_register::<VoutTrim>().await?;
        Ok(vout_trim.to_millivolts() as i16)
    }

    /// Set output voltage margin high (25h).
    /// Sets the voltage for 'Margin High' operation in millivolts.
    /// When margin high is activated, output voltage = VOUT_MARGIN_HIGH + VOUT_TRIM.
    pub async fn set_vout_margin_high(&mut self, voltage_mv: u16) -> Result<(), Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Create and write VOUT_MARGIN_HIGH with the appropriate mantissa
        let margin_high = VoutMarginHigh::from_millivolts(voltage_mv as u32, exponent);
        self.write_register(&margin_high).await
    }

    /// Read output voltage margin high (25h).
    /// Returns the margin high voltage in millivolts.
    pub async fn vout_margin_high(&mut self) -> Result<u16, Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Read VOUT_MARGIN_HIGH register
        let margin_high = self.read_register::<VoutMarginHigh>().await?;

        // Convert to millivolts using the exponent
        Ok(margin_high.to_millivolts(exponent) as u16)
    }

    /// Set output voltage margin low (26h).
    /// Sets the voltage for 'Margin Low' operation in millivolts.
    /// When margin low is activated, output voltage = VOUT_MARGIN_LOW + VOUT_TRIM.
    pub async fn set_vout_margin_low(&mut self, voltage_mv: u16) -> Result<(), Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Create and write VOUT_MARGIN_LOW with the appropriate mantissa
        let margin_low = VoutMarginLow::from_millivolts(voltage_mv as u32, exponent);
        self.write_register(&margin_low).await
    }

    /// Read output voltage margin low (26h).
    /// Returns the margin low voltage in millivolts.
    pub async fn vout_margin_low(&mut self) -> Result<u16, Error<E>> {
        // Get current VOUT_MODE to know the exponent
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;

        // Read VOUT_MARGIN_LOW register
        let margin_low = self.read_register::<VoutMarginLow>().await?;

        // Convert to millivolts using the exponent
        Ok(margin_low.to_millivolts(exponent) as u16)
    }

    pub async fn set_vout_transition_rate(&mut self, rate: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::VOUT_TRANSITION_RATE, rate).await
    }

    /// Set output voltage scale loop (29h).
    /// Maps between the commanded voltage and the voltage at the control circuit input.
    /// Also programs an internal precision resistor divider.
    pub async fn set_vout_scale_loop(&mut self, scale: VoutScaleLoop) -> Result<(), Error<E>> {
        self.write_register(&scale).await
    }

    /// Read output voltage scale loop (29h).
    /// Returns the scale factor between commanded voltage and control circuit input voltage.
    pub async fn vout_scale_loop(&mut self) -> Result<VoutScaleLoop, Error<E>> {
        self.read_register::<VoutScaleLoop>().await
    }

    // Protection Commands
    /// Set output overvoltage fault limit (40h).
    /// Sets the value that causes an output overvoltage fault.
    /// Hardware supports values from 105% to 140% of VOUT_COMMAND in 2.5% steps.
    pub async fn set_vout_ov_fault_limit(
        &mut self,
        limit: VoutOvFaultLimit,
    ) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read output overvoltage fault limit (40h).
    pub async fn vout_ov_fault_limit(&mut self) -> Result<VoutOvFaultLimit, Error<E>> {
        self.read_register::<VoutOvFaultLimit>().await
    }

    /// Set output overvoltage warning limit (42h).
    /// Sets the value that causes an output voltage high warning.
    /// Hardware supports values from 103% to 116% of VOUT_COMMAND in 1% steps.
    pub async fn set_vout_ov_warn_limit(&mut self, limit: VoutOvWarnLimit) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read output overvoltage warning limit (42h).
    pub async fn vout_ov_warn_limit(&mut self) -> Result<VoutOvWarnLimit, Error<E>> {
        self.read_register::<VoutOvWarnLimit>().await
    }

    /// Set output undervoltage warning limit (43h).
    /// Sets the value that causes an output voltage low warning.
    /// Hardware supports values from 84% to 97% of VOUT_COMMAND in 1% steps.
    pub async fn set_vout_uv_warn_limit(&mut self, limit: VoutUvWarnLimit) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read output undervoltage warning limit (43h).
    pub async fn vout_uv_warn_limit(&mut self) -> Result<VoutUvWarnLimit, Error<E>> {
        self.read_register::<VoutUvWarnLimit>().await
    }

    /// Set output undervoltage fault limit (44h).
    /// Sets the value that causes an undervoltage fault.
    /// Hardware supports values from 60% to 95% of VOUT_COMMAND in 2.5% steps.
    pub async fn set_vout_uv_fault_limit(
        &mut self,
        limit: VoutUvFaultLimit,
    ) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read output undervoltage fault limit (44h).
    pub async fn vout_uv_fault_limit(&mut self) -> Result<VoutUvFaultLimit, Error<E>> {
        self.read_register::<VoutUvFaultLimit>().await
    }

    pub async fn set_vout_uv_fault_response(
        &mut self,
        response: VoutUvFaultResponseReg,
    ) -> Result<(), Error<E>> {
        self.write_register(&response).await
    }

    pub async fn vout_uv_fault_response(&mut self) -> Result<VoutUvFaultResponseReg, Error<E>> {
        self.read_register::<VoutUvFaultResponseReg>().await
    }

    /// Set output overcurrent fault limit (46h).
    /// Sets the current that causes an overcurrent fault.
    /// Hardware supports 8 A to 62 A in 2-A steps per phase.
    pub async fn set_iout_oc_fault_limit(
        &mut self,
        limit: IoutOcFaultLimit,
    ) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read output overcurrent fault limit (46h).
    pub async fn iout_oc_fault_limit(&mut self) -> Result<IoutOcFaultLimit, Error<E>> {
        self.read_register::<IoutOcFaultLimit>().await
    }

    /// Set output overcurrent warning limit (4Ah).
    /// Sets the current that causes an overcurrent warning.
    /// Hardware supports 8 A to 62 A in 2-A steps per phase.
    pub async fn set_iout_oc_warn_limit(&mut self, limit: IoutOcWarnLimit) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read output overcurrent warning limit (4Ah).
    pub async fn iout_oc_warn_limit(&mut self) -> Result<IoutOcWarnLimit, Error<E>> {
        self.read_register::<IoutOcWarnLimit>().await
    }

    /// Set overtemperature fault limit (4Fh).
    /// Sets the temperature that causes an overtemperature fault.
    /// Supports values from 0°C to 160°C in 1°C steps.
    pub async fn set_ot_fault_limit(&mut self, limit: OtFaultLimit) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read overtemperature fault limit (4Fh).
    pub async fn ot_fault_limit(&mut self) -> Result<OtFaultLimit, Error<E>> {
        self.read_register::<OtFaultLimit>().await
    }

    pub async fn set_ot_fault_response(
        &mut self,
        response: OtFaultResponseReg,
    ) -> Result<(), Error<E>> {
        self.write_register(&response).await
    }

    pub async fn ot_fault_response(&mut self) -> Result<OtFaultResponseReg, Error<E>> {
        self.read_register::<OtFaultResponseReg>().await
    }

    /// Set overtemperature warning limit (51h).
    /// Sets the temperature that causes an overtemperature warning.
    /// Supports values from 0°C to 160°C in 1°C steps.
    pub async fn set_ot_warn_limit(&mut self, limit: OtWarnLimit) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read overtemperature warning limit (51h).
    pub async fn ot_warn_limit(&mut self) -> Result<OtWarnLimit, Error<E>> {
        self.read_register::<OtWarnLimit>().await
    }

    /// Set output overvoltage fault response (41h)
    pub async fn set_vout_ov_fault_response(
        &mut self,
        response: VoutOvFaultResponseReg,
    ) -> Result<(), Error<E>> {
        self.write_register(&response).await
    }

    /// Read output overvoltage fault response (41h)
    pub async fn vout_ov_fault_response(&mut self) -> Result<VoutOvFaultResponseReg, Error<E>> {
        self.read_register::<VoutOvFaultResponseReg>().await
    }

    /// Set output overcurrent fault response (47h)
    pub async fn set_iout_oc_fault_response(
        &mut self,
        response: IoutOcFaultResponseReg,
    ) -> Result<(), Error<E>> {
        self.write_register(&response).await
    }

    /// Read output overcurrent fault response (47h)
    pub async fn iout_oc_fault_response(&mut self) -> Result<IoutOcFaultResponseReg, Error<E>> {
        self.read_register::<IoutOcFaultResponseReg>().await
    }

    /// Set input overvoltage fault response (56h)
    pub async fn set_vin_ov_fault_response(
        &mut self,
        response: VinOvFaultResponseReg,
    ) -> Result<(), Error<E>> {
        self.write_register(&response).await
    }

    /// Read input overvoltage fault response (56h)
    pub async fn vin_ov_fault_response(&mut self) -> Result<VinOvFaultResponseReg, Error<E>> {
        self.read_register::<VinOvFaultResponseReg>().await
    }

    /// Set input overvoltage fault limit (55h).
    /// Sets the PVIN voltage, in volts, when a VIN_OV_FAULT is declared.
    /// Supports values from 4 V to 20 V in 0.25-V steps.
    pub async fn set_vin_ov_fault_limit(&mut self, limit: VinOvFaultLimit) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read input overvoltage fault limit (55h).
    /// Returns the PVIN overvoltage fault limit.
    pub async fn vin_ov_fault_limit(&mut self) -> Result<VinOvFaultLimit, Error<E>> {
        self.read_register::<VinOvFaultLimit>().await
    }

    /// Set input undervoltage warning limit (58h).
    /// Sets the PVIN voltage that causes an input undervoltage warning.
    /// Supports values from 2.5 V to 15.5 V.
    pub async fn set_vin_uv_warn_limit(&mut self, limit: VinUvWarnLimit) -> Result<(), Error<E>> {
        self.write_register(&limit).await
    }

    /// Read input undervoltage warning limit (58h).
    /// Returns the PVIN undervoltage warning limit.
    pub async fn vin_uv_warn_limit(&mut self) -> Result<VinUvWarnLimit, Error<E>> {
        self.read_register::<VinUvWarnLimit>().await
    }

    /// Set TON_MAX fault response (63h)
    pub async fn set_ton_max_fault_response(
        &mut self,
        response: TonMaxFaultResponseReg,
    ) -> Result<(), Error<E>> {
        self.write_register(&response).await
    }

    /// Read TON_MAX fault response (63h)
    pub async fn ton_max_fault_response(&mut self) -> Result<TonMaxFaultResponseReg, Error<E>> {
        self.read_register::<TonMaxFaultResponseReg>().await
    }

    // Status Commands
    pub async fn status_byte(&mut self) -> Result<StatusByte, Error<E>> {
        self.read_register::<StatusByte>().await
    }

    pub async fn status_word(&mut self) -> Result<StatusWord, Error<E>> {
        self.read_register::<StatusWord>().await
    }

    pub async fn status_vout(&mut self) -> Result<StatusVout, Error<E>> {
        self.read_register::<StatusVout>().await
    }

    pub async fn status_iout(&mut self) -> Result<StatusIout, Error<E>> {
        self.read_register::<StatusIout>().await
    }

    pub async fn status_input(&mut self) -> Result<StatusInput, Error<E>> {
        self.read_register::<StatusInput>().await
    }

    pub async fn status_temperature(&mut self) -> Result<StatusTemperature, Error<E>> {
        self.read_register::<StatusTemperature>().await
    }

    pub async fn status_cml(&mut self) -> Result<StatusCml, Error<E>> {
        self.read_register::<StatusCml>().await
    }

    pub async fn status_mfr_specific(&mut self) -> Result<StatusMfrSpecific, Error<E>> {
        self.read_register::<StatusMfrSpecific>().await
    }

    pub async fn status_other(&mut self) -> Result<StatusOther, Error<E>> {
        self.read_register::<StatusOther>().await
    }

    pub async fn status_phase(&mut self) -> Result<StatusPhase, Error<E>> {
        self.read_register::<StatusPhase>().await
    }

    // Telemetry Commands
    /// Read the input voltage (88h).
    /// Returns the input voltage as ReadVin which contains the SLinear11 format value.
    /// Use `.to_volts()` to convert to f32 voltage value.
    pub async fn vin(&mut self) -> Result<ReadVin, Error<E>> {
        self.read_register::<ReadVin>().await
    }

    /// Read the output voltage (8Bh).
    /// Returns the output voltage as ReadVout which contains the ULINEAR16 format value.
    /// The raw value is in the format specified by VOUT_MODE register.
    pub async fn vout(&mut self) -> Result<u16, Error<E>> {
        let mode = self.vout_mode().await?;
        let exponent = mode.exponent().value() as i8;
        let register = self.read_register::<ReadVout>().await?;

        Ok(VoutCommand(register.0).to_millivolts(exponent) as u16)
    }

    /// Read the output current (8Ch).
    /// Returns the output current as ReadIout which contains the SLinear11 format value.
    /// Use `.to_amperes()` to convert to f32 current value.
    pub async fn iout(&mut self) -> Result<ReadIout, Error<E>> {
        self.read_register::<ReadIout>().await
    }

    /// Read the temperature (8Dh).
    /// Returns the maximum power stage temperature as ReadTemperature which contains the SLinear11 format value.
    /// Use `.to_celsius()` to convert to f32 temperature value.
    pub async fn temperature(&mut self) -> Result<ReadTemperature, Error<E>> {
        self.read_register::<ReadTemperature>().await
    }

    /// Calculate output power from voltage and current measurements.
    /// Returns the output power in watts (W).
    pub async fn pout(&mut self) -> Result<f32, Error<E>> {
        let voltage_mv = self.vout().await?;
        let current = self.iout().await?;

        // Convert millivolts to volts and multiply by current in amperes
        let voltage_v = voltage_mv as f32 / 1000.0;
        let current_a = current.to_amperes();

        Ok(voltage_v * current_a)
    }

    // Configuration Commands
    /// Set switching frequency (33h).
    /// Sets the switching frequency in kHz.
    pub async fn set_frequency_switch(&mut self, freq: FrequencySwitch) -> Result<(), Error<E>> {
        self.write_register(&freq).await
    }

    /// Read switching frequency (33h).
    /// Returns the switching frequency setting.
    pub async fn frequency_switch(&mut self) -> Result<FrequencySwitch, Error<E>> {
        self.read_register::<FrequencySwitch>().await
    }

    /// Set VIN turn-on threshold (35h).
    /// Sets the input voltage at which power conversion starts.
    pub async fn set_vin_on(&mut self, threshold: VinOn) -> Result<(), Error<E>> {
        self.write_register(&threshold).await
    }

    /// Read VIN turn-on threshold (35h).
    /// Returns the input voltage turn-on threshold.
    pub async fn vin_on(&mut self) -> Result<VinOn, Error<E>> {
        self.read_register::<VinOn>().await
    }

    /// Set VIN turn-off threshold (36h).
    /// Sets the input voltage at which power conversion stops.
    pub async fn set_vin_off(&mut self, threshold: VinOff) -> Result<(), Error<E>> {
        self.write_register(&threshold).await
    }

    /// Read VIN turn-off threshold (36h).
    /// Returns the input voltage turn-off threshold.
    pub async fn vin_off(&mut self) -> Result<VinOff, Error<E>> {
        self.read_register::<VinOff>().await
    }

    pub async fn set_interleave(&mut self, config: Interleave) -> Result<(), Error<E>> {
        self.write_register(&config).await
    }

    pub async fn interleave(&mut self) -> Result<Interleave, Error<E>> {
        self.read_register::<Interleave>().await
    }

    pub async fn set_iout_cal_gain(&mut self, gain: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::IOUT_CAL_GAIN, gain).await
    }

    pub async fn set_iout_cal_offset(&mut self, offset: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::IOUT_CAL_OFFSET, offset).await
    }

    // Timing Commands
    pub async fn set_ton_delay(&mut self, delay: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::TON_DELAY, delay).await
    }

    pub async fn set_ton_rise(&mut self, time: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::TON_RISE, time).await
    }

    pub async fn set_toff_delay(&mut self, delay: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::TOFF_DELAY, delay).await
    }

    pub async fn set_toff_fall(&mut self, time: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::TOFF_FALL, time).await
    }

    // Memory Commands
    pub async fn store_user_all(&mut self) -> Result<(), Error<E>> {
        self.write_byte(Reg::STORE_USER_ALL, 0x00).await
    }

    pub async fn restore_user_all(&mut self) -> Result<(), Error<E>> {
        self.write_byte(Reg::RESTORE_USER_ALL, 0x00).await
    }

    pub async fn set_write_protect(&mut self, level: WriteProtect) -> Result<(), Error<E>> {
        self.write_register(&level).await
    }

    pub async fn write_protect(&mut self) -> Result<WriteProtect, Error<E>> {
        self.read_register::<WriteProtect>().await
    }

    pub async fn capability(&mut self) -> Result<Capability, Error<E>> {
        self.read_register::<Capability>().await
    }

    // Identification Commands
    /// Read the PMBus revision register (98h).
    /// Returns the PMBus specification revision that the device is compliant with.
    pub async fn pmbus_revision(&mut self) -> Result<PmbusRevision, Error<E>> {
        self.read_register::<PmbusRevision>().await
    }

    /// Read the IC device identification (ADh).
    /// Returns the device ID as IcDeviceId which can be checked against expected values.
    pub async fn device_id(&mut self) -> Result<IcDeviceId, Error<E>> {
        self.read_register_block::<IcDeviceId>().await
    }

    /// Read the IC device revision (AEh).
    /// Returns the device revision as IcDeviceRev with major and minor version numbers.
    pub async fn device_rev(&mut self) -> Result<IcDeviceRev, Error<E>> {
        self.read_register_block::<IcDeviceRev>().await
    }

    /// Read the manufacturer ID (99h).
    /// Returns the manufacturer's ID as MfrId which can be converted to string if ASCII.
    pub async fn mfr_id(&mut self) -> Result<MfrId, Error<E>> {
        self.read_register_block::<MfrId>().await
    }

    /// Write the manufacturer ID (99h).
    pub async fn set_mfr_id(&mut self, id: &MfrId) -> Result<(), Error<E>> {
        self.write_register_block(id).await
    }

    /// Read the manufacturer model (9Ah).
    /// Returns the manufacturer's model as MfrModel which can be converted to string if ASCII.
    pub async fn mfr_model(&mut self) -> Result<MfrModel, Error<E>> {
        self.read_register_block::<MfrModel>().await
    }

    /// Write the manufacturer model (9Ah).
    pub async fn set_mfr_model(&mut self, model: &MfrModel) -> Result<(), Error<E>> {
        self.write_register_block(model).await
    }

    /// Read the manufacturer revision (9Bh).
    /// Returns the manufacturer's revision as MfrRevision which can be converted to string if ASCII.
    pub async fn mfr_revision(&mut self) -> Result<MfrRevision, Error<E>> {
        self.read_register_block::<MfrRevision>().await
    }

    /// Write the manufacturer revision (9Bh).
    pub async fn set_mfr_revision(&mut self, revision: &MfrRevision) -> Result<(), Error<E>> {
        self.write_register_block(revision).await
    }

    /// Read the manufacturer serial number (9Eh).
    /// Returns the manufacturer's serial number as MfrSerial which can be converted to string if ASCII.
    pub async fn mfr_serial(&mut self) -> Result<MfrSerial, Error<E>> {
        self.read_register_block::<MfrSerial>().await
    }

    /// Write the manufacturer serial number (9Eh)1
    pub async fn set_mfr_serial(&mut self, serial: &MfrSerial) -> Result<(), Error<E>> {
        self.write_register_block(serial).await
    }

    // Manufacturer Specific Commands
    /// Set compensation configuration (B1h).
    /// Configures the control loop compensation parameters.
    pub async fn set_compensation_config(
        &mut self,
        config: &CompensationConfig,
    ) -> Result<(), Error<E>> {
        self.write_register_block(config).await
    }

    /// Read compensation configuration (B1h).
    /// Returns the control loop compensation parameters.
    pub async fn compensation_config(&mut self) -> Result<CompensationConfig, Error<E>> {
        self.read_register_block::<CompensationConfig>().await
    }

    /// Set power stage configuration (B5h).
    /// Allows adjusting the VDD5 regulator voltage.
    pub async fn set_power_stage_config(
        &mut self,
        config: PowerStageConfig,
    ) -> Result<(), Error<E>> {
        self.write_register(&config).await
    }

    /// Read power stage configuration (B5h).
    /// Returns the VDD5 voltage selection.
    pub async fn power_stage_config(&mut self) -> Result<PowerStageConfig, Error<E>> {
        self.read_register::<PowerStageConfig>().await
    }

    pub async fn set_sync_config(&mut self, config: SyncConfig) -> Result<(), Error<E>> {
        self.write_register(&config).await
    }

    pub async fn sync_config(&mut self) -> Result<SyncConfig, Error<E>> {
        self.read_register::<SyncConfig>().await
    }

    /// Set PGOOD configuration (E3h).
    /// Configures the power good signal delays and masks.
    pub async fn set_pgood_config(&mut self, config: PgoodConfig) -> Result<(), Error<E>> {
        self.write_register(&config).await
    }

    /// Read PGOOD configuration (E3h).
    /// Returns the power good signal configuration.
    pub async fn pgood_config(&mut self) -> Result<PgoodConfig, Error<E>> {
        self.read_register::<PgoodConfig>().await
    }

    /// Set stack configuration (ECh).
    /// Configures the multi-phase stack behavior.
    pub async fn set_stack_config(&mut self, config: StackConfig) -> Result<(), Error<E>> {
        self.write_register(&config).await
    }

    /// Read stack configuration (ECh).
    /// Returns the multi-phase configuration settings.
    pub async fn stack_config(&mut self) -> Result<StackConfig, Error<E>> {
        self.read_register::<StackConfig>().await
    }

    /// Set miscellaneous options (EDh).
    /// Configures various device settings including PEC, reset behavior, and ADC resolution.
    pub async fn set_misc_options(&mut self, options: MiscOptions) -> Result<(), Error<E>> {
        self.write_register(&options).await
    }

    /// Read miscellaneous options (EDh).
    /// Returns the current miscellaneous device settings.
    pub async fn misc_options(&mut self) -> Result<MiscOptions, Error<E>> {
        self.read_register::<MiscOptions>().await
    }

    /// Set pin detect override (EEh).
    /// Configures which settings use pin-detected values vs NVM values.
    pub async fn set_pin_detect_override(
        &mut self,
        override_config: PinDetectOverride,
    ) -> Result<(), Error<E>> {
        self.write_register(&override_config).await
    }

    /// Read pin detect override (EEh).
    /// Returns the current pin detect override configuration.
    pub async fn pin_detect_override(&mut self) -> Result<PinDetectOverride, Error<E>> {
        self.read_register::<PinDetectOverride>().await
    }

    /// Set device address (EFh).
    /// Programs the PMBus device address.
    pub async fn set_device_address(&mut self, address: DeviceAddress) -> Result<(), Error<E>> {
        self.write_register(&address).await
    }

    /// Read device address (EFh).
    /// Returns the current PMBus device address.
    pub async fn device_address(&mut self) -> Result<DeviceAddress, Error<E>> {
        self.read_register::<DeviceAddress>().await
    }

    /// Set telemetry configuration (D0h).
    /// Configures the priority and averaging for each channel of the internal telemetry system.
    pub async fn set_telemetry_config(&mut self, config: &TelemetryConfig) -> Result<(), Error<E>> {
        self.write_register_block(config).await
    }

    /// Read telemetry configuration (D0h).
    /// Returns the telemetry priority and averaging settings.
    pub async fn telemetry_config(&mut self) -> Result<TelemetryConfig, Error<E>> {
        self.read_register_block::<TelemetryConfig>().await
    }

    /// Read NVM checksum (F0h).
    /// Returns the CRC-16 checksum for the current NVM settings.
    /// This is a read-only register.
    pub async fn nvm_checksum(&mut self) -> Result<NvmChecksum, Error<E>> {
        self.read_register::<NvmChecksum>().await
    }

    pub async fn simulate_fault(&mut self, faults: u16) -> Result<(), Error<E>> {
        self.write_word(Reg::MFR_SPECIFIC_33, faults).await
    }
}
