use std::fs::File;
use std::io::Write;
use image::ImageReader;

pub fn convert_with_quality(
    input_path: &str,
    output_path: &str,
    quality: f32,
) -> anyhow::Result<(), Box<dyn std::error::Error>> {
    let img = ImageReader::open(input_path)?
        .decode()?;

    // 如果需要调整尺寸，可以在这里处理
    // let img = img.resize(800, 600, image::imageops::FilterType::Lanczos3);

    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();

    let encoder = webp::Encoder::from_rgba(&rgba, w, h);
    let webp = encoder.encode(quality.clamp(0.0, 100.0));

    let mut file = File::create(output_path)?;
    file.write(&webp)?;
    
    println!("✓ 已转换: {} -> {}", input_path, output_path);

    Ok(())
}