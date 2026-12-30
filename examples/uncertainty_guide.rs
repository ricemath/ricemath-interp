//! The example of docs/guide/numbers-with-an-uncertainty.md.
use ricemath_interp::{Extrapolate, Linear};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let temperature_c = [0.0_f64, 10.0, 20.0];
    let resistance_ohm = [100.0, 103.9, 107.8];
    let std_dev_ohm = [0.1, 0.1, 0.1];
    let plain = Linear::new(&temperature_c, &resistance_ohm, Extrapolate::Error)?.value(15.0)?;
    let mut out = std::io::stdout().lock();
    writeln!(out, "plain: {plain} ohm")?;
    let (value, std_dev) =
        ricemath_interp::uncertain::linear_u(&temperature_c, &resistance_ohm, &std_dev_ohm, 15.0)?;
    writeln!(out, "uncertain: {value} ohm, std_dev {std_dev} ohm")?;
    Ok(())
}
