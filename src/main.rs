use std::io::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <imput_image> <output.baw>", args[0]);
        std::process::exit(1);
    }

    let img = image::open(&args[1])?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();

    let file = std::fs::File::create(&args[2])?;
    let mut writer = std::io::BufWriter::new(file);

    // Header
    writer.write_all(b"W")?;
    writer.write_all(&width.to_le_bytes())?;
    writer.write_all(b"H")?;
    writer.write_all(&height.to_le_bytes())?;

    // Pixel data
    writer.write_all(b"D")?;
    for y in 0..height {
        for x in 0..width {
            let [r, g, b, _] = rgba.get_pixel(x, y).0;
            let gray = (r as u16 + g as u16 + b as u16) / 3;
            let bit: u8 = if gray > 0x7F { 1 } else { 0 };
            writer.write_all(&[bit])?;
        }
    }
    
    
    writer.flush()?;
    Ok(())
}
