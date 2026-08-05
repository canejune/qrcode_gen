use anyhow::{anyhow, Context, Result};
use qrcode::render::unicode;
use qrcode::{EcLevel, QrCode};
use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn parse_ecc_level(level_str: &str) -> Result<EcLevel> {
    match level_str.to_uppercase().as_str() {
        "L" | "LOW" => Ok(EcLevel::L),
        "M" | "MEDIUM" => Ok(EcLevel::M),
        "Q" | "QUARTILE" => Ok(EcLevel::Q),
        "H" | "HIGH" => Ok(EcLevel::H),
        _ => Err(anyhow!(
            "Invalid ECC level: '{}'. Valid levels are L, M, Q, H.",
            level_str
        )),
    }
}

pub fn generate_terminal_string(data: &str, ecc: EcLevel) -> Result<String> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), ecc)
        .context("Failed to encode data into QR code")?;

    let string = code
        .render::<unicode::Dense1x2>()
        .dark_color(unicode::Dense1x2::Light)
        .light_color(unicode::Dense1x2::Dark)
        .build();

    Ok(string)
}

pub fn save_qr_code(data: &str, output_path: &Path, ecc: EcLevel, size: u32) -> Result<()> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), ecc)
        .context("Failed to encode data into QR code")?;

    let extension = output_path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png")
        .to_lowercase();

    if extension == "svg" {
        let svg_data = code
            .render::<qrcode::render::svg::Color>()
            .min_dimensions(size, size)
            .build();
        let mut file = File::create(output_path)
            .with_context(|| format!("Failed to create output file: {}", output_path.display()))?;
        file.write_all(svg_data.as_bytes())
            .with_context(|| format!("Failed to write SVG content to {}", output_path.display()))?;
    } else {
        // Default to PNG or image format supported by `image` crate
        let image = code.render::<image::Luma<u8>>().min_dimensions(size, size).build();
        image
            .save(output_path)
            .with_context(|| format!("Failed to save image to {}", output_path.display()))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_ecc_level() {
        assert_eq!(parse_ecc_level("L").unwrap(), EcLevel::L);
        assert_eq!(parse_ecc_level("m").unwrap(), EcLevel::M);
        assert_eq!(parse_ecc_level("Q").unwrap(), EcLevel::Q);
        assert_eq!(parse_ecc_level("HIGH").unwrap(), EcLevel::H);
        assert!(parse_ecc_level("invalid").is_err());
    }

    #[test]
    fn test_generate_terminal_string() {
        let result = generate_terminal_string("https://github.com/canejune", EcLevel::M);
        assert!(result.is_ok());
        let qr_str = result.unwrap();
        assert!(!qr_str.is_empty());
    }

    #[test]
    fn test_save_qr_code_png() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().with_extension("png");

        let result = save_qr_code("https://github.com/canejune", &path, EcLevel::M, 200);
        assert!(result.is_ok());
        assert!(path.exists());
        assert!(std::fs::metadata(&path).unwrap().len() > 0);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_save_qr_code_svg() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path().with_extension("svg");

        let result = save_qr_code("https://github.com/canejune", &path, EcLevel::M, 200);
        assert!(result.is_ok());
        assert!(path.exists());
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("<svg"));

        let _ = std::fs::remove_file(path);
    }
}

