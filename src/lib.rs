#![no_std]
// ==============================================================================
// General Information:
// ==============================================================================
// * The Slave SPI mode must be pre-configured via the CFG pins (CFG[2:0] = 0b001).
//
// * The Slave SPI port is command-oriented and must be operated according to the
//   Lattice sysCONFIG usage guide. Programming requires executing a sequence of
//   commands from different command classes.
//
// * Read Commands: Consist of an 8-bit Opcode, followed by 24 dummy bits
//   (giving the FPGA time to process), after which the actual data (usually a
//   32-bit value) is read (e.g., see READ_ID).
//
// * Write Commands: Consist of an 8-bit Opcode, followed by 24 dummy bits for
//   internal FPGA processing, and then the actual data payload is transmitted
//   (e.g., see BITSTREAM_BURST).
//
// * Simple Commands: Consist of just the 8-bit Opcode followed by 24 dummy bits.
//   For these commands, the exact number of dummy bits technically doesn't matter,
//   but 24 is the standard protocol.
//
// * IMPORTANT:
//   Every single transaction or command must assert the Chip Select (CS) pin at
//   the beginning and deassert it at the end. CS cannot simply remain active (LOW)
//   continuously across multiple commands! Conversely, it must never be deasserted
//   (pulled HIGH) in the middle of an ongoing command sequence.
// ==============================================================================

use defmt::trace;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async::digital::Wait;
use embedded_hal_async::spi::{Error as SpiError, SpiBus};

#[derive(Debug, defmt::Format)]
/// Error type for ECP5 configuration errors.
pub enum Ecp5ConfigError<E: SpiError> {
    SpiError(E),
    DoneNotHigh,
    InvalidBitstream,
}

/// Reads the ID of a Lattice ECP5 FPGA in Slave SPI mode. This correlates to the product type and can be used to verify that the correct device is connected.
/// Look in SysConfig Application Note for the expected ID values for different ECP5 variants.
///
/// # Parameters
/// * `spi`: The async SPI interface (configured with `embassy_rp::spi::Spi`).
/// * `cs`: Chip Select pin (Output).
/// # Returns
/// * `Ok([u8; 4])`: The 4-byte ID
/// * `Err(Ecp5ConfigError)`: An error occurred during the SPI transaction.
pub async fn read_id<SPI: SpiBus>(
    spi: &mut SPI,
    cs: &mut impl OutputPin,
) -> Result<[u8; 4], Ecp5ConfigError<SPI::Error>> {
    let mut id_response = [0u8; 4];
    let _ = cs.set_low();
    spi.write(&[0xe0, 0x00, 0x00, 0x00])
        .await
        .map_err(|e| Ecp5ConfigError::SpiError(e))?;
    spi.read(&mut id_response)
        .await
        .map_err(|e| Ecp5ConfigError::SpiError(e))?;
    trace!(
        "ECP5 ID read: {:02X} {:02X} {:02X} {:02X}",
        id_response[0], id_response[1], id_response[2], id_response[3]
    );
    let _ = cs.set_high();
    Ok(id_response)
}

/// Enable the internal sysCONFIG engine of the Lattice ECP5 FPGA in Slave SPI mode. This is done by sending the ISC_ENABLE command (0xC6).
pub async fn isc_enable<SPI: SpiBus>(
    spi: &mut SPI,
    cs: &mut impl OutputPin,
) -> Result<(), Ecp5ConfigError<SPI::Error>> {
    let _ = cs.set_low();
    spi.write(&[0xc6, 0x00, 0x00, 0x00])
        .await
        .map_err(|e| Ecp5ConfigError::SpiError(e))?;
    trace!("ISC_ENABLE Command sent.");
    let _ = cs.set_high();
    Ok(())
}

/// Erase the internal configuration memory of the Lattice ECP5 FPGA in Slave SPI mode. This is done by sending the ISC_ERASE command (0x0E). It will take some time for the erase operation to complete, so a delay is included after sending the command.
pub async fn i2c_erase<SPI: SpiBus>(
    spi: &mut SPI,
    cs: &mut impl OutputPin,
    delay: &mut impl embedded_hal::delay::DelayNs,
) -> Result<(), Ecp5ConfigError<SPI::Error>> {
    let _ = cs.set_low();
    spi.write(&[0x0e, 0x00, 0x00, 0x00])
        .await
        .map_err(|e| Ecp5ConfigError::SpiError(e))?;
    trace!("ISC_ERASE Command sent and waits for erase to complete.");
    delay.delay_ms(250);
    let _ = cs.set_high();
    Ok(())
}

/// Send the LSC_BITSTREAM_BURST command (0x7A) to the Lattice ECP5 FPGA in Slave SPI mode, followed by the actual bitstream data. This command initiates the programming of the FPGA with the provided bitstream.
///
/// # Parameters
/// * `spi`: The async SPI interface (configured with `embassy_rp::spi::Spi`).
/// * `cs`: Chip Select pin (Output).
/// * `bitstream`: The byte array containing the .bit file data to be programmed into the FPGA.
/// # Returns
/// * `Ok(())`: The command and bitstream were successfully sent.
/// * `Err(Ecp5ConfigError)`: An error occurred during the SPI transaction.
pub async fn lsc_bitstream_burst<SPI: SpiBus>(
    spi: &mut SPI,
    cs: &mut impl OutputPin,
    bitstream: &[u8],
) -> Result<(), Ecp5ConfigError<SPI::Error>> {
    let _ = cs.set_low();
    spi.write(&[0x7a, 0x00, 0x00, 0x00])
        .await
        .map_err(|e| Ecp5ConfigError::SpiError(e))?;
    trace!("LSC_BITSTREAM_BURST Command sent. Transmitting bitstream...");

    // Send the actual bitstream while keeping CS low
    spi.write(bitstream)
        .await
        .map_err(|e| Ecp5ConfigError::SpiError(e))?;
    trace!(
        "Bitstream transmission complete ({} bytes).",
        bitstream.len()
    );
    let _ = cs.set_high();
    Ok(())
}

/// Disable the internal sysCONFIG engine of the Lattice ECP5 FPGA in Slave SPI mode. This is done by sending the ISC_DISABLE command (0x26).
pub async fn isc_disable<SPI: SpiBus>(
    spi: &mut SPI,
    cs: &mut impl OutputPin,
) -> Result<(), Ecp5ConfigError<SPI::Error>> {
    let _ = cs.set_low();
    spi.write(&[0x26, 0x00, 0x00, 0x00])
        .await
        .map_err(|e| Ecp5ConfigError::SpiError(e))?;
    trace!("ISC_DISABLE Command sent.");
    let _ = cs.set_high();
    Ok(())
}

/// Programs a Lattice ECP5 FPGA in Slave SPI mode. This does not have a timeout!
///
/// # Parameters
/// * `spi`: The async SPI interface (configured with `embassy_rp::spi::Spi`).
/// * `cs`: Chip Select pin (Output).
/// * `programn`: PROGRAMN pin (Output).
/// * `initn`: INITN pin (Input).
/// * `done`: DONE pin (Input).
/// * `bitstream`: The byte array containing the .bit file data.
///
/// # Returns
/// * `Ok([u8; 4])`: The 4-byte ID of the programmed FPGA (to verify the right product type)
/// * `Err(Ecp5ConfigError)`: An error occurred during the programming process
pub async fn program_ecp5<SPI: SpiBus>(
    spi: &mut SPI,
    cs: &mut impl OutputPin,
    programn: &mut impl OutputPin,
    initn: &mut (impl InputPin + Wait),
    _done: &mut (impl InputPin + Wait),
    delay: &mut impl embedded_hal::delay::DelayNs,
    bitstream: &[u8],
) -> Result<[u8; 4], Ecp5ConfigError<SPI::Error>> {
    let _ = cs.set_high();

    // 1. FPGA Reset Sequence
    let _ = programn.set_low();
    delay.delay_ms(2);

    // Wait for the FPGA to register the reset
    let _ = initn.wait_for_low().await;

    // Release reset
    let _ = programn.set_high();
    let _ = initn.wait_for_high().await;

    // IMPORTANT: According to the sysCONFIG datasheet, we must wait
    // after INITN goes HIGH for the internal sysCONFIG engine to be ready.
    delay.delay_ms(50);

    // 2. Start SPI Transmission

    // Read ID Command (optional, but useful for verification that the right device is connected)
    let target_id = read_id(spi, cs).await?;
    trace!(
        "Programming ECP5 with ID: {:02X} {:02X} {:02X} {:02X}",
        target_id[0], target_id[1], target_id[2], target_id[3]
    );
    delay.delay_ms(20);

    // --- ISC_ENABLE Command (0xC6) ---
    isc_enable(spi, cs).await?;
    delay.delay_ms(20);

    // --- ISC_ERASE Command (0x0E) ---
    i2c_erase(spi, cs, delay).await?;
    delay.delay_ms(20); // Datasheet specifies at least 200ms

    // --- LSC_BITSTREAM_BURST Command (0x7A) ---
    lsc_bitstream_burst(spi, cs, bitstream).await?;
    delay.delay_ms(20);

    // --- ISC_DISABLE Command (0x26) ---
    isc_disable(spi, cs).await?;
    delay.delay_ms(20);

    // TODO: Check DONE pin to verify successful programming (on my custom PCB DONE pin is not asserted, so this check is skipped because my LEDs start to blink!)

    Ok(target_id)
}
