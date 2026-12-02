# is31fl3729-driver

[![Crates.io](https://img.shields.io/crates/v/is31fl3729-driver.svg)](https://crates.io/crates/is31fl3729-driver)
[![Documentation](https://docs.rs/is31fl3729-driver/badge.svg)](https://docs.rs/is31fl3729-driver)

Sync and async Rust no_std embedded-hal driver for the [Lumissil IS31FL3729](https://www.lumissil.com/productsdetail/IS31FL3729.html) I2C LED matrix IC.

## Features

* Low-level register driver.
* High-level buffered driver.
* Blocking and asynchronous implementation.
* Compatibility with [embedded-graphics](https://docs.rs/embedded-graphics).
* Compatibility with [smart-leds](https://docs.rs/smart-leds).

## Usage

```rust,ignore
use is31fl3729_driver::{Address, IS31FL3729};

// 9 SW rows × 15 CS columns, global current 10, full sink current on every CS
let mut matrix = IS31FL3729::<_, 9, 15>::new(i2c, Address::AdGnd, 10, [0xFF; 15])?;
matrix.enable()?;

matrix.set_led(1, 1, 128)?; // SW1, CS1
matrix.flush()?;
```

