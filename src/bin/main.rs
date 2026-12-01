#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::timer::timg::TimerGroup;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 2.0.0
    // generator parameters: -o esp32c3 -o unstable-hal -o embassy

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut led1 =
        Output::new(peripherals.GPIO0, Level::Low, OutputConfig::default());
    let mut led2 =
        Output::new(peripherals.GPIO1, Level::Low, OutputConfig::default());
    let mut led3 =
        Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());
    loop {
        led1.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led1.set_low();
        Timer::after(Duration::from_millis(500)).await;

        led2.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led2.set_low();
        Timer::after(Duration::from_millis(500)).await;

        led3.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led3.set_low();
        Timer::after(Duration::from_millis(500)).await;
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.2.2/examples
}
