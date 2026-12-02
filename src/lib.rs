#![no_std]

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c;

pub const DEFAULT_ADDRESS: u8 = 0x38;

const CMD_SOFT_RESET: u8 = 0xBA;
const CMD_INIT: [u8; 3] = [0xE1, 0x08, 0x00];
const CMD_MEASURE: [u8; 3] = [0xAC, 0x33, 0x00];

const STATUS_BUSY: u8 = 1 << 7;
const STATUS_CALIBRATED: u8 = 1 << 3;

const FULL_SCALE: u64 = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    I2c(E),
    NotCalibrated,
    Timeout,
}

impl<E> From<E> for Error<E> {
    fn from(e: E) -> Self {
        Error::I2c(e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measurement {
    raw_humidity: u32,
    raw_temperature: u32,
}

impl Measurement {
    pub fn raw_humidity(&self) -> u32 {
        self.raw_humidity
    }

    pub fn raw_temperature(&self) -> u32 {
        self.raw_temperature
    }

    pub fn humidity_centi_percent(&self) -> u32 {
        (self.raw_humidity as u64 * 10_000 / FULL_SCALE) as u32
    }

    pub fn temperature_centi_celsius(&self) -> i32 {
        (self.raw_temperature as i64 * 20_000 / FULL_SCALE as i64 - 5_000)
            as i32
    }

    pub fn humidity_percent(&self) -> f32 {
        self.raw_humidity as f32 * 100.0 / FULL_SCALE as f32
    }

    pub fn temperature_celsius(&self) -> f32 {
        self.raw_temperature as f32 * 200.0 / FULL_SCALE as f32 - 50.0
    }
}

pub struct Aht10<I2C, D> {
    i2c: I2C,
    delay: D,
    address: u8,
}

impl<I2C, D> Aht10<I2C, D>
where
    I2C: I2c,
    D: DelayNs,
{
    pub fn new(i2c: I2C, delay: D) -> Self {
        Self::with_address(i2c, delay, DEFAULT_ADDRESS)
    }

    pub fn with_address(i2c: I2C, delay: D, address: u8) -> Self {
        Self {
            i2c,
            delay,
            address,
        }
    }

    pub fn release(self) -> (I2C, D) {
        (self.i2c, self.delay)
    }

    pub async fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        self.delay.delay_ms(40).await;

        self.i2c.write(self.address, &[CMD_SOFT_RESET]).await?;
        self.delay.delay_ms(20).await;

        self.i2c.write(self.address, &CMD_INIT).await?;
        self.delay.delay_ms(10).await;

        let status = self.read_status().await?;
        if status & STATUS_CALIBRATED == 0 {
            return Err(Error::NotCalibrated);
        }
        Ok(())
    }

    pub async fn soft_reset(&mut self) -> Result<(), Error<I2C::Error>> {
        self.i2c.write(self.address, &[CMD_SOFT_RESET]).await?;
        self.delay.delay_ms(20).await;
        Ok(())
    }

    pub async fn read_status(&mut self) -> Result<u8, Error<I2C::Error>> {
        let mut buf = [0u8; 1];
        self.i2c.read(self.address, &mut buf).await?;
        Ok(buf[0])
    }

    pub async fn measure(&mut self) -> Result<Measurement, Error<I2C::Error>> {
        self.i2c.write(self.address, &CMD_MEASURE).await?;
        // Типичное время измерения — 75 мс.
        self.delay.delay_ms(80).await;

        let mut buf = [0u8; 6];
        for _ in 0..5 {
            self.i2c.read(self.address, &mut buf).await?;
            if buf[0] & STATUS_BUSY == 0 {
                return Ok(Self::parse(&buf));
            }
            self.delay.delay_ms(10).await;
        }
        Err(Error::Timeout)
    }

    fn parse(buf: &[u8; 6]) -> Measurement {
        let raw_humidity = ((buf[1] as u32) << 12)
            | ((buf[2] as u32) << 4)
            | ((buf[3] as u32) >> 4);
        let raw_temperature = (((buf[3] & 0x0F) as u32) << 16)
            | ((buf[4] as u32) << 8)
            | buf[5] as u32;
        Measurement {
            raw_humidity,
            raw_temperature,
        }
    }
}
