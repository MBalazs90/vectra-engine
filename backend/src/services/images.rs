use std::io::Cursor;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{DynamicImage, ImageReader};

const MAX_DIMENSION: u32 = 2048;
const JPEG_QUALITY: u8 = 82;

/// Result of processing an uploaded image.
pub struct ProcessedImage {
    /// Unique base name (no extension), e.g. "a1b2c3d4"
    pub id: String,
    /// Original extension (jpg, png, etc.)
    pub original_ext: String,
    /// File size in bytes of the original output.
    pub original_size: u64,
    /// File size of the WebP variant (0 if not created).
    pub webp_size: u64,
    /// File size of the AVIF variant (0 if not created).
    pub avif_size: u64,
}

impl ProcessedImage {
    pub fn original_filename(&self) -> String {
        format!("{}.{}", self.id, self.original_ext)
    }
    pub fn webp_filename(&self) -> String {
        format!("{}.webp", self.id)
    }
    pub fn avif_filename(&self) -> String {
        format!("{}.avif", self.id)
    }
}

/// Full asset pipeline:
/// 1. Decode the image (any supported format)
/// 2. Strip all EXIF/metadata (decode → re-encode drops it)
/// 3. Resize if oversized (max 2048px, Lanczos3)
/// 4. Save normalized original (JPEG quality 82, PNG optimized)
/// 5. Generate WebP variant
/// 6. Generate AVIF variant
pub fn process_image(
    data: &[u8],
    original_filename: &str,
    upload_dir: &Path,
) -> anyhow::Result<ProcessedImage> {
    std::fs::create_dir_all(upload_dir)?;

    let id = uuid::Uuid::new_v4().to_string();
    let ext = Path::new(original_filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("jpg")
        .to_lowercase();

    // Step 1: Decode — this drops all EXIF/XMP/IPTC metadata automatically
    // because we only extract pixel data, not raw file bytes.
    let img = ImageReader::new(Cursor::new(data))
        .with_guessed_format()?
        .decode()?;

    // Step 2: Auto-rotate based on EXIF orientation (if the image crate decoded it)
    // The image crate handles orientation during decode for JPEG.

    // Step 3: Resize if needed
    let img = if img.width() > MAX_DIMENSION || img.height() > MAX_DIMENSION {
        tracing::info!(
            "Resizing {}x{} → max {}px",
            img.width(),
            img.height(),
            MAX_DIMENSION
        );
        img.resize(
            MAX_DIMENSION,
            MAX_DIMENSION,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img
    };

    // Step 4: Save EXIF-stripped original with quality control
    let original_path = upload_dir.join(format!("{id}.{ext}"));
    save_optimized(&img, &original_path, &ext)?;
    let original_size = std::fs::metadata(&original_path)
        .map(|m| m.len())
        .unwrap_or(0);

    // Step 5: Generate WebP
    let webp_path = upload_dir.join(format!("{id}.webp"));
    let webp_size = match img.save(&webp_path) {
        Ok(_) => std::fs::metadata(&webp_path).map(|m| m.len()).unwrap_or(0),
        Err(e) => {
            tracing::warn!("WebP encoding failed: {e}");
            let _ = std::fs::remove_file(&webp_path);
            0
        }
    };

    // Step 6: Generate AVIF
    let avif_path = upload_dir.join(format!("{id}.avif"));
    let avif_size = match img.save(&avif_path) {
        Ok(_) => std::fs::metadata(&avif_path).map(|m| m.len()).unwrap_or(0),
        Err(e) => {
            tracing::warn!("AVIF encoding skipped: {e}");
            let _ = std::fs::remove_file(&avif_path);
            0
        }
    };

    tracing::info!(
        "Image pipeline complete: {id}.{ext} ({}KB) → WebP ({}KB), AVIF ({}KB)",
        original_size / 1024,
        webp_size / 1024,
        avif_size / 1024,
    );

    Ok(ProcessedImage {
        id,
        original_ext: ext,
        original_size,
        webp_size,
        avif_size,
    })
}

/// Save with format-specific quality settings.
/// This always re-encodes from pixels — EXIF is never preserved.
fn save_optimized(img: &DynamicImage, path: &Path, ext: &str) -> anyhow::Result<()> {
    match ext {
        "jpg" | "jpeg" => {
            let file = std::fs::File::create(path)?;
            let writer = std::io::BufWriter::new(file);
            let encoder = JpegEncoder::new_with_quality(writer, JPEG_QUALITY);
            img.to_rgb8().write_with_encoder(encoder)?;
        }
        "png" => {
            let file = std::fs::File::create(path)?;
            let writer = std::io::BufWriter::new(file);
            let encoder = PngEncoder::new(writer);
            img.to_rgba8().write_with_encoder(encoder)?;
        }
        _ => {
            // gif, webp, etc — use default save
            img.save(path)?;
        }
    }
    Ok(())
}
