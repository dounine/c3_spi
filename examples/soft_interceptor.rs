#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use core::cell::RefCell;
use critical_section::Mutex;
use defmt::info;
use dwm1000::DWM1000;
use embassy_executor::Spawner;
use embassy_time::{with_timeout, Duration, Timer};
use embedded_hal_bus::i2c::CriticalSectionDevice;
use embedded_hal_bus::spi::ExclusiveDevice;
use esp_println::{print, println};
use hal::clock::CpuClock;
use hal::delay::Delay;
use hal::dma::{DmaRxBuf, DmaTxBuf};
use hal::gpio::interconnect::{OutputSignal, PeripheralOutput};
use hal::gpio::{Event, Input, InputConfig, InputPin, Io, Level, Output, OutputConfig, OutputPin};
use hal::i2c::master::SoftwareTimeout::PerByte;
use hal::interrupt::software::{SoftwareInterrupt, SoftwareInterruptControl};
use hal::interrupt::Priority;
use hal::ledc::channel::ChannelIFace;
use hal::ledc::timer::TimerIFace;
use hal::ledc::{channel, timer, LSGlobalClkSource, Ledc, LowSpeed};
use hal::spi::master::{Config as SpiConfig, SpiDmaBus};
use hal::spi::master::{Spi, SpiDma};
use hal::spi::{BitOrder, Mode};
use hal::time::Rate;
use hal::timer::systimer::SystemTimer;
use hal::timer::timg::TimerGroup;
use hal::uart::Config;
use hal::{dma_buffers, handler};
use mfrc522::comm::blocking::spi::SpiInterface;
use mfrc522::Mfrc522;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

//软件中断，跟外部GPIO无关，可以自由控制
static SWINT0: Mutex<RefCell<Option<SoftwareInterrupt<0>>>> = Mutex::new(RefCell::new(None));

// 5. 中断服务程序（需短小高效）
#[handler(priority = Priority::Priority1)]
fn swint0_handler() {
    // ... 执行快速逻辑（如设置标志位）
    critical_section::with(|cs| {
        if let Some(swint) = SWINT0.borrow_ref(cs).as_ref() {
            info!("收到触发了,开始做事情");
            swint.reset();
        }
    })
}
#[embassy_executor::task]
async fn task_fire() {
    // loop {
        Timer::after_secs(1).await;
        //手动触发中断或者自动定时触断
        critical_section::with(|cs| {
            if let Some(swint) = SWINT0.borrow_ref(cs).as_ref() {
                info!("触发中断");
                swint.raise(); // 主动触发软件中断
            }
        });
    // }
}
#[esp_hal_embassy::main]
async fn main(spawner: Spawner) {
    rtt_target::rtt_init_defmt!();

    esp_alloc::heap_allocator!(size: 64 * 1024);
    let config = hal::Config::default().with_cpu_clock(CpuClock::max());

    let peripherals = hal::init(config);
    let time = TimerGroup::new(peripherals.TIMG1);
    esp_hal_embassy::init(time.timer0);

    // 1. 初始化软件中断控制器
    let mut sw_int = SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    critical_section::with(|cs| {
        // 2. 绑定中断服务程序（ISR）
        sw_int
            .software_interrupt0
            .set_interrupt_handler(swint0_handler);
        // 3. 存储中断对象到全局变量
        SWINT0
            .borrow_ref_mut(cs)
            .replace(sw_int.software_interrupt0);
    });
    info!("init done");
    spawner.spawn(task_fire()).unwrap(); //异步任务
    loop {
        Timer::after(Duration::from_secs(1)).await;
    }
}
