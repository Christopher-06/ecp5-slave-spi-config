# ecp5-slave-spi-config

This minimal project provides the core utilities required to configure and interact with a Lattice ECP5 FPGA via the Slave SPI interface. 

It implements essential base commands of the sysCONFIG protocol and provides a complete `program_ecp5` flow, allowing you to load a full bitstream onto the FPGA directly from a microcontroller. 

By utilizing the `embedded-hal` and `embedded-hal-async` abstractions, this library is hardware-agnostic and can be used with any microcontroller ecosystem that implements these traits. An example utilizing the RP235x is provided in the `example` directory. The `lib.rs` file is heavily commented and serves as a practical reference on how to correctly structure Lattice sysCONFIG SPI transactions (e.g., proper Chip Select handling).

## Usage

Because this is a very minimal crate (< 300 lines of code including comments), it is not published on crates.io. You can easily include it in your Rust project by adding the GitHub repository link directly to your `Cargo.toml`:

```toml
[dependencies]
ecp5-slave-spi-config = { git = "[https://github.com/Christopher-06/ecp5-slave-spi-config](https://github.com/Christopher-06/ecp5-slave-spi-config)" }
```

## Contributing

This project is kept intentionally minimal, but contributions are very welcome. If you have questions, encounter issues, or want to submit a Pull Request to implement further sysCONFIG commands, feel free to do so.


## License

This project is licensed under the MIT License.


*Documentation was created with the help of AI