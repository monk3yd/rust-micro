//! Button-controlled LED on Raspberry Pi Pico 2W
//!
//! Press the button (GP14, pull-up) to light the external LED on GP15.
//! Release to turn it off. The button connects to GND, so pressed = LOW.
#![no_std]
#![no_main]

use defmt::*;
use defmt_rtt as _;
use embedded_hal::digital::{OutputPin, InputPin};
use panic_probe as _;
use rp235x_hal::{self as hal, entry};
use rp235x_hal::{pac};

// We're using the HAL directly (no BSP) so we name pins by GPIO number.
// Pico 2W: onboard LED is behind the CYW43 Wi-Fi chip, so we drive an
// external LED on GP15 instead.

/// Tell the Boot ROM about our application
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

#[entry]
fn main() -> ! {
    info!("Program start");
    let mut pac = pac::Peripherals::take().unwrap();
    let sio = hal::Sio::new(pac.SIO);
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // ---- Configure GPIO ----
    //
    // Pico 2W: onboard LED is behind the CYW43 Wi-Fi chip, not a direct GPIO.
    // We use an external LED on GP15 with a push-pull output.
    // The button on GP14 uses the internal pull-up resistor — pressing it shorts
    // the pin to GND, so pressed = LOW, released = HIGH.
    let mut led_pin = pins.gpio15.into_push_pull_output();
    let mut button_pin = pins.gpio14.into_pull_up_input();
    // ---- Main loop ----
    //
    // Poll the button state and mirror it to the LED.
    // Pull-up means:  pressed = LOW  → LED on
    //                 released = HIGH → LED off
    loop {
        if button_pin.is_low().unwrap() {
            led_pin.set_high().unwrap();
        } else {
            led_pin.set_low().unwrap();
        }
    }
}

/// Program metadata for `picotool info`
#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [rp235x_hal::binary_info::EntryAddr; 5] = [
    rp235x_hal::binary_info::rp_cargo_bin_name!(),
    rp235x_hal::binary_info::rp_cargo_version!(),
    rp235x_hal::binary_info::rp_program_description!(c"Button-controlled LED on Pico 2W"),
    rp235x_hal::binary_info::rp_cargo_homepage_url!(),
    rp235x_hal::binary_info::rp_program_build_attribute!(),
];

// End of file
