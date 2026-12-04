#![no_std]
#![no_main]

use cortex_m::asm;
use cortex_m_rt::entry;
use panic_halt as _;
use stm32f3xx_hal::{self as _, gpio::GpioExt, hal::digital::v2::OutputPin, pac, rcc::RccExt};

const DEFAULT_SLEEP_DURATION: u32 = 2_000_000;

macro_rules! debug_log {
    ($($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        {
            let _ = cortex_m_semihosting::hprintln!($($arg)*);
        }
    }};
}

fn light_led<T: OutputPin>(led: &mut T, sleep_duration: Option<u32>)
where
    T::Error: core::fmt::Debug,
{
    let delay = match sleep_duration {
        Some(sd) => sd,
        None => DEFAULT_SLEEP_DURATION,
    };

    led.set_high().unwrap();
    asm::delay(delay);
    led.set_low().unwrap();
}

#[entry]
fn main() -> ! {
    debug_log!("Starting firmware");

    let pac_peripherals = pac::Peripherals::take().unwrap();

    let mut rcc = pac_peripherals.RCC.constrain();
    let mut gpio_e = pac_peripherals.GPIOE.split(&mut rcc.ahb);

    // Initialize LEDs in clockwise order.
    let mut leds = [
        // LD3 - Red
        gpio_e
            .pe9
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
        // LD5 - Orange
        gpio_e
            .pe10
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
        // LD7 - Green
        gpio_e
            .pe11
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
        // LD9 - Blue
        gpio_e
            .pe12
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
        // LD10 - Red
        gpio_e
            .pe13
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
        // LD8 - Orange
        gpio_e
            .pe14
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
        // LD6 - Green
        gpio_e
            .pe15
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
        // LD4 - Blue
        gpio_e
            .pe8
            .into_push_pull_output(&mut gpio_e.moder, &mut gpio_e.otyper)
            .downgrade(),
    ];

    debug_log!("Initialization complete");
    loop {
        for led in leds.iter_mut() {
            light_led(led, Some(250_000));
        }
    }
}
