#![no_std]
#![no_main]

use cortex_m::asm;
use cortex_m_rt::entry;
use panic_halt as _;
use stm32f3xx_hal::{self as _, gpio::GpioExt, hal::digital::v2::OutputPin, pac, rcc::RccExt};

#[entry]
fn main() -> ! {
    let peripherals = pac::Peripherals::take().unwrap();

    let mut rcc = peripherals.RCC.constrain();
    let mut gpio_e = peripherals.GPIOE.split(&mut rcc.ahb);
    let mut gpio_a = peripherals.GPIOA.split(&mut rcc.ahb);

    let mut led_e = gpio_e
        .pe8
        .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper);

    let mut led_a = gpio_a
        .pa8
        .into_push_pull_output(&mut gpio_a.moder, &mut gpio_a.otyper);

    loop {
        led_e.set_high().unwrap();
        asm::delay(2_000_000);
        led_a.set_high().unwrap();
        asm::delay(2_000_000);

        led_e.set_low().unwrap();
        asm::delay(2_000_000);
        led_a.set_low().unwrap();
        asm::delay(2_000_000);
    }
}
