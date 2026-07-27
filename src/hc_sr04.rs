use arduino_hal::port::{Pin, mode::{Output, Input, Floating}};
use arduino_hal::hal::pac::TC2;
use panic_halt as _;

pub fn get_dist(trig: &mut Pin<Output>, echo: &Pin<Input<Floating>>, timer: &TC2) -> u16 { // 1000 = nothing
    timer.tccr2a
        .write(|w| w.wgm2().bits(0b0).com2a().match_clear());
    timer.tccr2b
        .write(|w| w.wgm22().bit(false).cs2().prescale_1024());
    
    trig.set_high();
    arduino_hal::delay_us(10);
    trig.set_low();

    while echo.is_low() {}

    // set timer to zero
    timer.tcnt2.write(|w| w.bits(0));

    // wait signal
    while echo.is_high() {}

    let go_time: u16 = (timer.tcnt2.read().bits()).into();
    go_time
}
