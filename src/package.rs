use std::{
    io::{Cursor, Read, Write},
    path::Path,
};

use anyhow::{Context, Result, bail};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::theme::{Metadata, Theme};

const MAX_PACKAGE_SIZE: u64 = 512 * 1024 * 1024;

pub type Assets = Vec<(String, Vec<u8>)>;

pub fn export(path: &Path, theme: &Theme, metadata: &Metadata, assets: &Assets) -> Result<()> {
    let asset_names = assets
        .iter()
        .map(|(name, _)| format!("assets/{name}"))
        .collect::<Vec<_>>();
    theme
        .validate(metadata, &asset_names)
        .map_err(anyhow::Error::msg)?;

    let file = std::fs::File::create(path)
        .with_context(|| format!("No se pudo crear {}", path.display()))?;
    let mut archive = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);

    archive.start_file("theme.json", options)?;
    archive.write_all(&serde_json::to_vec_pretty(theme)?)?;
    archive.start_file("metadata.json", options)?;
    archive.write_all(&serde_json::to_vec_pretty(metadata)?)?;
    for (name, bytes) in assets {
        let safe_name = safe_asset_name(name)?;
        archive.start_file(format!("assets/{safe_name}"), options)?;
        archive.write_all(bytes)?;
    }
    archive.finish()?;
    Ok(())
}

pub fn import(path: &Path) -> Result<(Theme, Metadata, Assets)> {
    let file = std::fs::File::open(path)
        .with_context(|| format!("No se pudo abrir {}", path.display()))?;
    import_archive(file)
}

pub fn import_bytes(bytes: &[u8]) -> Result<(Theme, Metadata, Assets)> {
    import_archive(Cursor::new(bytes))
}

fn import_archive<R: Read + std::io::Seek>(reader: R) -> Result<(Theme, Metadata, Assets)> {
    let mut archive = ZipArchive::new(reader).context("El archivo no es un tema ZIP válido")?;
    let mut theme_json = None;
    let mut metadata_json = None;
    let mut assets = Vec::new();
    let mut asset_names = std::collections::HashSet::new();
    let mut total_size = 0u64;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_owned();
        let size = entry.size();
        // El límite se aplica al contenido descomprimido para frenar ZIP bombs.
        total_size = total_size.saturating_add(size);
        if total_size > MAX_PACKAGE_SIZE {
            bail!("El tema supera el límite de tamaño de 512 MiB.");
        }
        let mut bytes = Vec::with_capacity(size.min(MAX_PACKAGE_SIZE) as usize);
        entry.read_to_end(&mut bytes)?;
        match name.as_str() {
            "theme.json" => {
                if theme_json.replace(bytes).is_some() {
                    bail!("El paquete contiene más de un theme.json.");
                }
            }
            "metadata.json" => {
                if metadata_json.replace(bytes).is_some() {
                    bail!("El paquete contiene más de un metadata.json.");
                }
            }
            _ if name.starts_with("assets/") => {
                let relative = &name["assets/".len()..];
                let safe_name = safe_asset_name(relative)?;
                if !asset_names.insert(safe_name.clone()) {
                    bail!("El paquete contiene una textura duplicada: {safe_name}");
                }
                decode_asset(&bytes)
                    .with_context(|| format!("Textura inválida en el paquete: {safe_name}"))?;
                assets.push((safe_name, bytes));
            }
            _ => {}
        }
    }

    let theme: Theme =
        serde_json::from_slice(&theme_json.context("El paquete no contiene theme.json")?)
            .context("theme.json no tiene un formato válido")?;
    let metadata: Metadata =
        serde_json::from_slice(&metadata_json.context("El paquete no contiene metadata.json")?)
            .context("metadata.json no tiene un formato válido")?;
    let names = assets
        .iter()
        .map(|(name, _)| format!("assets/{name}"))
        .collect::<Vec<_>>();
    theme
        .validate(&metadata, &names)
        .map_err(anyhow::Error::msg)?;

    Ok((theme, metadata, assets))
}

pub fn safe_asset_name(name: &str) -> Result<String> {
    let path = Path::new(name);
    if name.is_empty()
        || path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        bail!("Nombre de textura no válido: {name}");
    }
    Ok(path.to_string_lossy().replace('\\', "/"))
}

pub fn decode_asset(bytes: &[u8]) -> Result<image::RgbaImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .context("No se pudo identificar el formato de imagen")?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().context("No se pudo leer la imagen")?;
    Ok(decoded.to_rgba8())
}

// cSpell:ignore hotspot

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Frame, THEME_FORMAT_VERSION};

    #[test]
    fn rejects_paths_that_escape_asset_directory() {
        assert!(safe_asset_name("../outside.png").is_err());
        assert!(safe_asset_name("C:\\outside.png").is_err());
        assert_eq!(
            safe_asset_name("pointer/arrow.png").unwrap(),
            "pointer/arrow.png"
        );
    }

    #[test]
    fn exported_theme_can_be_opened_again() {
        let path =
            std::env::temp_dir().join(format!("mouse-anima-{}-roundtrip.zip", std::process::id()));
        let mut theme = Theme {
            format_version: THEME_FORMAT_VERSION,
            cursors: serde_json::from_value(serde_json::json!([{
                "role": "default",
                "animation": {
                    "frames": [{
                        "texture": "assets/pointer.png",
                        "duration_ms": 100,
                        "hotspot_x": 1,
                        "hotspot_y": 1
                    }],
                    "looped": true
                }
            }]))
            .unwrap(),
            transitions: Vec::new(),
        };
        let metadata = Metadata::default();
        let mut png = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            1,
            1,
            image::Rgba([0, 0, 0, 255]),
        ))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
        let assets = vec![("pointer.png".to_owned(), png.into_inner())];
        export(&path, &theme, &metadata, &assets).unwrap();
        let (opened_theme, opened_metadata, opened_assets) = import(&path).unwrap();
        assert_eq!(opened_theme, theme);
        assert_eq!(opened_metadata, metadata);
        assert_eq!(opened_assets, assets);
        std::fs::remove_file(path).unwrap();

        theme.cursors[0].animation.frames.push(Frame {
            texture: "../escape.png".to_owned(),
            duration_ms: 100,
            hotspot_x: 0,
            hotspot_y: 0,
        });
        assert!(
            theme
                .validate(&metadata, &["assets/pointer.png".to_owned()])
                .is_err()
        );
    }

    #[test]
    fn bundled_default_theme_is_installable() {
        let (theme, metadata, assets) =
            import_bytes(include_bytes!("../themes/Gatito-Negro.zip")).unwrap();
        assert_eq!(metadata.name, "Michito Nocturno");
        assert_eq!(theme.cursors.len(), 13);
        assert_eq!(theme.transitions.len(), 156);
        assert_eq!(assets.len(), 31);
        assert_eq!(theme.cursors[0].animation.frames.len(), 6);
        assert_eq!(theme.cursors[0].animation.frames[0].hotspot_x, 95);
        assert_eq!(theme.cursors[0].animation.frames[0].hotspot_y, 99);
        let click = theme
            .cursors
            .iter()
            .find(|cursor| cursor.role == "click")
            .unwrap();
        assert_eq!(click.animation.frames.len(), 3);
        assert!(!click.animation.looped);
    }
}
