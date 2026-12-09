#[cfg(not(feature = "async"))]
use core::fmt::Debug;
#[cfg(not(feature = "async"))]
use eeprom24x::{Eeprom24x, Eeprom24xTrait, SlaveAddr};
#[cfg(not(feature = "async"))]
use embedded_hal::delay::DelayNs;
#[cfg(not(feature = "async"))]
use linux_embedded_hal::{Delay, I2cdev};

#[cfg(not(feature = "async"))]
fn run<E: Debug>(eeprom: &mut impl Eeprom24xTrait<Error = E>) {
    let memory_address = 0x1234;
    let data = 0xAB;

    eeprom.write_byte(memory_address, data).unwrap();

    Delay.delay_ms(5u32);

    let read_data = eeprom.read_byte(memory_address).unwrap();

    println!(
        "Read memory address: {}, retrieved content: {}",
        memory_address, &read_data
    );
}

#[cfg(not(feature = "async"))]
fn main() {
    let dev = I2cdev::new("/dev/i2c-1").unwrap();
    let address = SlaveAddr::default();
    let mut eeprom = Eeprom24x::new_24x256(dev, address);

    run(&mut eeprom);

    let _dev = eeprom.destroy(); // Get the I2C device back
}

#[cfg(feature = "async")]
fn main() {
    panic!("Feature `async` must NOT be enabled to run this example.");
}
