//! Potentiometer-controlled RGB LED — full rainbow spectrum on Pico 2W
//!
//! Turn the potentiometer (GP26, ADC0) to change the RGB LED color.
#![no_std]
#![no_main]

use defmt::*;
use defmt_rtt as _;
use embedded_hal::pwm::SetDutyCycle;
use embedded_hal_02::adc::OneShot;
use panic_probe as _;
use rp235x_hal::{self as hal, entry, pac};

#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

#[entry]
fn main() -> ! {
    info!("RGB start");
    let mut pac = pac::Peripherals::take().unwrap();
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);
    let sio = hal::Sio::new(pac.SIO);

    let _clocks = hal::clocks::init_clocks_and_plls(
        12_000_000,
        pac.XOSC, pac.CLOCKS, pac.PLL_SYS, pac.PLL_USB,
        &mut pac.RESETS, &mut watchdog,
    ).ok().unwrap();

    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0, pac.PADS_BANK0, sio.gpio_bank0, &mut pac.RESETS,
    );

    // ---- PWM setup ----
    let pwm_slices = hal::pwm::Slices::new(pac.PWM, &mut pac.RESETS);

    let mut pwm0 = pwm_slices.pwm0;
    let mut pwm1 = pwm_slices.pwm1;
    pwm0.enable();
    pwm1.enable();

    let mut ch_r = pwm0.channel_a;
    let _ = ch_r.output_to(pins.gpio16);
    ch_r.set_enabled(true);

    let mut ch_g = pwm0.channel_b;
    let _ = ch_g.output_to(pins.gpio17);
    ch_g.set_enabled(true);

    let mut ch_b = pwm1.channel_a;
    let _ = ch_b.output_to(pins.gpio18);
    ch_b.set_enabled(true);

    ch_r.set_duty_cycle(0).unwrap();
    ch_g.set_duty_cycle(0).unwrap();
    ch_b.set_duty_cycle(0).unwrap();

    // ---- ADC setup ----
    let mut adc = hal::Adc::new(pac.ADC, &mut pac.RESETS);
    let mut pot_pin = hal::adc::AdcPin::new(pins.gpio26.into_floating_input()).unwrap();

    // ---- Main loop ----
    loop {
        let raw: u16 = adc.read(&mut pot_pin).unwrap();
        let (r, g, b) = hue_to_rgb(raw);
        ch_r.set_duty_cycle(r).unwrap();
        ch_g.set_duty_cycle(g).unwrap();
        ch_b.set_duty_cycle(b).unwrap();
    }
}

/// Convert hue 0–4095 to RGB duty cycles (0–65535).
/// 6-region color wheel: R→Y→G→C→B→M→R
fn hue_to_rgb(hue: u16) -> (u16, u16, u16) {
    let region = hue as u32 / 682;
    let rem = (hue as u32 % 682) as u16;
    let up = ((rem as u32 * 65535) / 682) as u16;
    let down = 65535u16 - up;
    match region {
        0 => (65535, up, 0),
        1 => (down, 65535, 0),
        2 => (0, 65535, up),
        3 => (0, down, 65535),
        4 => (up, 0, 65535),
        5 => (65535, 0, down),
        _ => (0, 0, 0),
    }
}

#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [rp235x_hal::binary_info::EntryAddr; 5] = [
    rp235x_hal::binary_info::rp_cargo_bin_name!(),
    rp235x_hal::binary_info::rp_cargo_version!(),
    rp235x_hal::binary_info::rp_program_description!(c"Potentiometer rainbow RGB on Pico 2W"),
    rp235x_hal::binary_info::rp_cargo_homepage_url!(),
    rp235x_hal::binary_info::rp_program_build_attribute!(),
];
