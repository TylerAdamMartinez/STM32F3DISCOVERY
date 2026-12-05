#![no_std]
#![no_main]

use cortex_m_rt::entry;
use stm32f3xx_hal::{
    self as _,
    delay::Delay,
    flash::FlashExt,
    gpio::GpioExt,
    hal::{blocking::delay::DelayMs, digital::v2::OutputPin},
    pac,
    rcc::RccExt,
};

#[cfg(debug_assertions)]
use defmt_rtt as _;

#[cfg(debug_assertions)]
use panic_probe as _;

#[cfg(not(debug_assertions))]
use panic_halt as _;

const DEFAULT_SLEEP_DURATION_IN_MS: u32 = 2_000;

macro_rules! debug_log {
    ($($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        {
            let _ = defmt::debug!($($arg)*);
        }
    }};
}

fn light_led<T: OutputPin>(led: &mut T, delay: &mut Delay, sleep_duration: Option<u32>)
where
    T::Error: core::fmt::Debug,
{
    let duration = sleep_duration.unwrap_or(DEFAULT_SLEEP_DURATION_IN_MS);

    led.set_high().unwrap();
    delay.delay_ms(duration);
    led.set_low().unwrap();
}

#[entry]
fn main() -> ! {
    debug_log!("Starting firmware");

    let pac_peripherals = pac::Peripherals::take().unwrap();
    let cortex_m_peripherals = cortex_m::Peripherals::take().unwrap();

    let mut flash = pac_peripherals.FLASH.constrain();
    let mut rcc = pac_peripherals.RCC.constrain();

    let clocks = rcc.cfgr.freeze(&mut flash.acr);
    let mut delay = Delay::new(cortex_m_peripherals.SYST, clocks);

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
        for (index, led) in leds.iter_mut().enumerate() {
            debug_log!("Now lighting LED {}", index + 1);
            light_led(led, &mut delay, Some(100));
        }
    }
}
