#![no_std]
#![no_main]

/// Example runs on RP235x and programs ECP5 via Slave SPI interface (ECP5 with 25k LUTs)
use defmt::info;
use ecp5_slave_spi_config::program_ecp5;
use embassy_executor::Spawner;
use embassy_rp::{
    bind_interrupts,
    clocks::ClockConfig,
    gpio::{Input, Level, Output, Pull},
    peripherals::{DMA_CH0, DMA_CH1},
    spi::{Config, Phase, Polarity, Spi},
};
use embassy_time::Delay;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    DMA_IRQ_0 => embassy_rp::dma::InterruptHandler<DMA_CH0>, embassy_rp::dma::InterruptHandler<DMA_CH1>;
});

static BITSTREAM: &[u8] = include_bytes!("../platform.bit");

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let config = embassy_rp::config::Config::new(ClockConfig::rosc());
    let p = embassy_rp::init(config);

    info!("Starting ECP5 programming example...");

    let pin_clk = p.PIN_22;
    let pin_mosi = p.PIN_23;
    let pin_miso = p.PIN_20;

    let pin_cs = p.PIN_21;
    let pin_programn = p.PIN_18;
    let pin_initn = p.PIN_19;
    let pin_done = p.PIN_17;
    let pin_holdn = p.PIN_25;

    let mut spi_config = Config::default();
    spi_config.frequency = 30_000_000; // 30 MHz
    spi_config.phase = Phase::CaptureOnFirstTransition; // Mode 0
    spi_config.polarity = Polarity::IdleLow; // Mode 0

    let mut spi = Spi::new(
        p.SPI0, pin_clk, pin_mosi, pin_miso, p.DMA_CH0, p.DMA_CH1, Irqs, spi_config,
    );

    let mut cs = Output::new(pin_cs, Level::High);
    let mut programn = Output::new(pin_programn, Level::High);
    let mut initn = Input::new(pin_initn, Pull::Up);
    let mut done = Input::new(pin_done, Pull::Up);

    // Set cfg pins to Slave SPI (001) (if not hardwired)
    // let mut cfg0 = Output::new(p.PIN_10, Level::High);
    // let mut cfg1 = Output::new(p.PIN_11, Level::Low);
    // let mut cfg2 = Output::new(p.PIN_12, Level::Low);

    // HOLDN Pin set to high (not skip any bits, optional)
    let mut holdn = Output::new(pin_holdn, Level::High);
    holdn.set_high();

    // program ecp5
    let result = program_ecp5(
        &mut spi,
        &mut cs,
        &mut programn,
        &mut initn,
        &mut done,
        &mut Delay,
        BITSTREAM,
    )
    .await;

    match result {
        Ok(_) => defmt::info!("FPGA programming completed successfully."),
        Err(e) => defmt::error!("Error during FPGA programming: {:?}", e),
    }

    loop {}
}
