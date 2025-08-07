#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use defmt::info;
use dwm1000::DWM1000;
use embassy_executor::Spawner;
use embassy_time::{with_timeout, Duration, Timer};
use embedded_hal_bus::i2c::CriticalSectionDevice;
use embedded_hal_bus::spi::ExclusiveDevice;
use hal::clock::CpuClock;
use hal::delay::Delay;
use hal::gpio::interconnect::{OutputSignal, PeripheralOutput};
use hal::gpio::{InputConfig, InputPin, Level, Output, OutputConfig, OutputPin};
use hal::i2c::master::SoftwareTimeout::PerByte;
use hal::ledc::channel::ChannelIFace;
use hal::ledc::timer::TimerIFace;
use hal::ledc::{channel, timer, LSGlobalClkSource, Ledc, LowSpeed};
use hal::spi::master::Spi;
use hal::spi::master::{Config as SpiConfig, SpiDmaBus};
use hal::spi::Mode;
use hal::time::Rate;
use hal::timer::systimer::SystemTimer;
use hal::timer::timg::TimerGroup;
use hal::uart::Config;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();
#[embassy_executor::task]
async fn task1(mut led: Output<'static>) {
    loop {
        led.toggle();
        info!("task1");
        Timer::after_secs(1).await;
    }
}
#[esp_hal_embassy::main]
async fn main(spawner: Spawner) {
    // generator version: 0.5.0
    rtt_target::rtt_init_defmt!();

    esp_alloc::heap_allocator!(size: 64 * 1024);

    let config = hal::Config::default().with_cpu_clock(CpuClock::max());

    let peripherals = hal::init(config);

    // let timer0 = SystemTimer::new(peripherals.SYSTIMER);

    let time = TimerGroup::new(peripherals.TIMG1);

    esp_hal_embassy::init(time.timer0);

    // let result = with_timeout(Duration::from_secs(1), async {
    //     info!("come in");
    //     Timer::after_secs(2).await;
    //     info!("timeout");
    // }).await;

    info!("Embassy initialized!");

    let mut led1: Output = Output::new(peripherals.GPIO8, Level::High, OutputConfig::default());
    // TODO: Spawn some tasks
    // let _ = spawner;
    //gpio21 rest
    //gpio20 wakeup

    // let led = peripherals.GPIO8;
    // let mut ledc = Ledc::new(peripherals.LEDC);
    // ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
    // let mut lstimer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    // lstimer0
    //     .configure(timer::config::Config {
    //         duty: timer::config::Duty::Duty5Bit,
    //         clock_source: timer::LSClockSource::APBClk,
    //         frequency: Rate::from_khz(24),
    //     })
    //     .unwrap();
    //
    // let mut channel0 = ledc.channel(channel::Number::Channel0, led);
    // channel0
    //     .configure(channel::config::Config {
    //         timer: &lstimer0,
    //         duty_pct: 10,
    //         pin_config: channel::config::PinConfig::PushPull,
    //     })
    //     .unwrap();

    // let spi_bus = Spi::new(
    //     peripherals.SPI2,
    //     SpiConfig::default()
    //         .with_mode(Mode::_0)
    //         .with_frequency(Rate::from_mhz(60)),
    // )
    // .unwrap();
    //
    // let cs = Output::new(peripherals.GPIO13, Level::Low, OutputConfig::default());
    // let delay = Delay::new();
    // let spi_device = ExclusiveDevice::new(spi_bus, cs, delay).unwrap();
    // let dwm = DWM1000::new(spi_device);

    loop {
        // channel0.start_duty_fade(0,100,1000).unwrap();
        // while channel0.is_duty_fade_running() {}
        // channel0.start_duty_fade(100, 0, 1000).unwrap();
        // while channel0.is_duty_fade_running() {}
        info!("Hello world!");
        // ledc.toggle();
        Timer::after(Duration::from_secs(1)).await;
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.0.0-rc.0/examples/src/bin
}
