//! Headless scientific export: no window or GPU required.
use std::fs::File;
use std::io::{self, BufWriter};
use stellar_collapse::stellar::{Preset, write_csv};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut preset = Preset::Sun;
    let mut samples = 2001;
    let mut output = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--preset" => {
                preset = match args.next().as_deref() {
                    Some("sun") => Preset::Sun,
                    Some("core") => Preset::Core,
                    Some("massive") => Preset::Massive,
                    _ => return Err("--preset requires sun, core, or massive".into()),
                }
            }
            "--samples" => samples = args.next().ok_or("--samples requires a count")?.parse()?,
            "--output" => output = Some(args.next().ok_or("--output requires a path")?),
            "--help" | "-h" => {
                println!(
                    "collapse_report [--preset sun|core|massive] [--samples 2001] [--output path.csv]\n\nExact pressureless Oppenheimer-Snyder collapse in SI units.\nSolar preset is hypothetical; it is not the Sun's evolutionary fate.\nCSV uses logarithmic-radius sampling; proper_time_s is physical.\nEmpty photon shift means no escaping outward surface photon.\nWithout --output, writes CSV to stdout."
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown option: {arg}. Use --help.").into()),
        }
    }
    // Validate before opening an output path, so bad input cannot truncate it.
    if !(2..=1_000_000).contains(&samples) {
        return Err("--samples must be in 2..=1000000".into());
    }
    let p = preset.parameters();
    eprintln!(
        "{}: M={:.6e} kg, R0={:.6e} m, Rs={:.9} m, free fall={:.9} s, horizon-to-singularity={:.9e} s",
        preset.name(),
        p.mass_kg(),
        p.initial_radius_m(),
        p.schwarzschild_radius_m(),
        p.free_fall_seconds(),
        p.crossing().remaining_s
    );
    if let Some(path) = output {
        write_csv(BufWriter::new(File::create(&path)?), preset, samples)?;
        eprintln!("Wrote {samples} samples to {path}");
    } else {
        write_csv(io::stdout().lock(), preset, samples)?;
    }
    Ok(())
}
