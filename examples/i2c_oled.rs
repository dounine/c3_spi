#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use alloc::format;
use defmt::info;
use dwm1000::DWM1000;
use embassy_executor::Spawner;
use embassy_time::{with_timeout, Duration, Timer};
use embedded_graphics::mono_font::ascii::{FONT_10X20, FONT_6X10, FONT_8X13};
use embedded_graphics::mono_font::iso_8859_7::FONT_6X12;
use embedded_graphics::mono_font::MonoTextStyleBuilder;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::Point;
use embedded_graphics::text::{Baseline, Text};
use embedded_graphics::Drawable;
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
use ssd1306::mode::DisplayConfigAsync;
use ssd1306::prelude::DisplayRotation;
use ssd1306::size::DisplaySize128x64;
use ssd1306::{I2CDisplayInterface, Ssd1306Async};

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
    rtt_target::rtt_init_defmt!();
    esp_alloc::heap_allocator!(size: 64 * 1024);

    let config = hal::Config::default().with_cpu_clock(CpuClock::max());

    let peripherals = hal::init(config);

    let time = TimerGroup::new(peripherals.TIMG1);

    esp_hal_embassy::init(time.timer0);
    //oled 引脚
    //gpio8 sda
    //gpio9 scl

    let i2c_bus = hal::i2c::master::I2c::new(
        peripherals.I2C0,
        hal::i2c::master::Config::default().with_frequency(Rate::from_khz(400)),
    )
    .unwrap()
    .with_sda(peripherals.GPIO3)
    .with_scl(peripherals.GPIO4)
    .into_async();

    let interface = I2CDisplayInterface::new(i2c_bus);
    let mut display = Ssd1306Async::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .set_brightness(Brightness::High)
        .into_buffered_graphics_mode();
    display.init().await.unwrap();

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_8X13)
        .text_color(BinaryColor::On)
        .build();

    let mut count = 0;
    loop {
        let text = format!("Hello count: {}", count);

        display.clear_buffer();

        Text::with_baseline(&text, Point::new(0, 16), text_style, Baseline::Top)
            .draw(&mut display)
            .unwrap();

        display.flush().await.unwrap();
        Timer::after(Duration::from_millis(500)).await;
        count += 1;
    }
}
