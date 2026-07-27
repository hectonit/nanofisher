#![no_std]
#![no_main]

mod hc_sr04;

use arduino_hal::prelude::*;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    let mut red = pins.d2.into_output();
    red.set_low();

    let tc2 = dp.TC2;
    let mut trig = pins.d13.into_output().downgrade();
    let echo = pins.d12.downgrade();

    let mut cnt: u32 = 0;
    loop {
        let dist = hc_sr04::get_dist(&mut trig, &echo, &tc2);
        let d: u32 = if dist > 100 {
            0
        } else if dist > 80 {
            10
        } else if dist > 60 {
            9
        } else if dist > 50 {
            8
        } else if dist > 40 {
            7
        } else if dist > 30 {
            6
        } else if dist > 20 {
            5
        } else if dist > 15 {
            4
        } else if dist > 10 {
            3
        } else if dist > 5 {
            2
        } else {
            1
        };

        if d != 0 && cnt % d == 0 {
            red.set_high();
        }
        arduino_hal::delay_ms(100);
        red.set_low();
        cnt += 1;
    }
}
