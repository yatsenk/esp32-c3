#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_hal::clock::CpuClock;
use esp_hal::i2c::master::{Config, I2c};
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;

use embassy_executor::Spawner;
use embassy_time::{Delay, Duration, Timer};
use esp32_c3::Aht10;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let sda = peripherals.GPIO4;
    let scl = peripherals.GPIO5;
    let i2c = I2c::new(peripherals.I2C0, Config::default())
        .expect("Failed to create I2C bus")
        .with_sda(sda)
        .with_scl(scl)
        .into_async();

    println!("aht10 sensor was initialized");
    let mut sensor = Aht10::new(i2c, Delay);
    sensor.init().await.expect("AHT10 init failed");

    loop {
        if let Ok(m) = sensor.measure().await {
            let t = m.temperature_centi_celsius();
            let h = m.humidity_centi_percent();

            println!("temperature: {}\n humidity: {}", t, h);
        }
        Timer::after(Duration::from_secs(10)).await;
    }
}
