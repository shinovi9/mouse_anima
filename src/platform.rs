use std::path::PathBuf;

use anyhow::{Context, Result, bail};

#[cfg(target_os = "linux")]
use crate::theme::Animation;
use crate::{
    package::{Assets, decode_asset},
    theme::{Metadata, Theme},
};

pub fn install(theme: &Theme, metadata: &Metadata, assets: &Assets) -> Result<String> {
    #[cfg(target_os = "macos")]
    {
        let _ = (theme, metadata, assets);
        bail!("macOS permite exportar temas, pero no instalarlos como cursor del sistema.");
    }
    #[cfg(not(target_os = "macos"))]
    {
        let names = assets
            .iter()
            .map(|(name, _)| format!("assets/{name}"))
            .collect::<Vec<_>>();
        theme
            .validate(metadata, &names)
            .map_err(anyhow::Error::msg)?;
        let destination = theme_directory(&metadata.name)?;
        std::fs::create_dir_all(&destination)
            .with_context(|| format!("No se pudo crear {}", destination.display()))?;

        #[cfg(target_os = "linux")]
        install_linux(theme, metadata, &destination, assets)?;
        #[cfg(target_os = "windows")]
        install_windows(theme, &destination, assets)?;

        Ok(destination.display().to_string())
    }
}

fn theme_directory(name: &str) -> Result<PathBuf> {
    let folder = name
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_owned();
    if folder.is_empty() {
        bail!("El nombre del tema no produce un nombre de carpeta válido.");
    }

    #[cfg(target_os = "linux")]
    {
        let root = dirs::data_local_dir().context("No se pudo localizar ~/.local/share")?;
        Ok(root.join("icons").join(folder))
    }
    #[cfg(target_os = "windows")]
    {
        let root = dirs::data_local_dir().context("No se pudo localizar la carpeta de datos")?;
        Ok(root.join("MouseAnima").join("Cursors").join(folder))
    }
    #[cfg(target_os = "macos")]
    {
        let root = dirs::data_local_dir().context("No se pudo localizar la carpeta de datos")?;
        Ok(root.join("MouseAnima").join(folder))
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = folder;
        bail!("La instalación no está disponible en este sistema operativo.");
    }
}

#[cfg(target_os = "linux")]
fn install_linux(
    theme: &Theme,
    metadata: &Metadata,
    destination: &std::path::Path,
    assets: &Assets,
) -> Result<()> {
    let cursor_dir = destination.join("cursors");
    std::fs::create_dir_all(&cursor_dir)?;
    let asset_map = assets
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect::<std::collections::HashMap<_, _>>();
    let mut installed_roles = std::collections::HashSet::new();
    for cursor in &theme.cursors {
        let role = linux_cursor_name(&cursor.role);
        if !installed_roles.insert(role) {
            bail!("Más de un cursor se asigna al rol del sistema {role}.");
        }
        let bytes = xcursor(&cursor.animation, &asset_map)?;
        std::fs::write(cursor_dir.join(role), bytes)?;
    }
    std::fs::write(
        destination.join("index.theme"),
        format!(
            "[Icon Theme]\nName={}\nComment=Mouse Anima cursor theme\nInherits=Adwaita\n",
            metadata.name.replace('\r', " ").replace('\n', " ")
        ),
    )?;

    let activation = std::process::Command::new("gsettings")
        .args([
            "set",
            "org.gnome.desktop.interface",
            "cursor-theme",
            destination
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .as_ref(),
        ])
        .status();
    match activation {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => bail!(
            "Los archivos se instalaron, pero GNOME no activó el tema (gsettings terminó con {status}). Selecciónalo en la configuración del escritorio."
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).context("No se pudo comprobar la activación del tema en GNOME"),
    }
}

#[cfg(target_os = "linux")]
fn linux_cursor_name(role: &str) -> &str {
    match role.to_ascii_lowercase().as_str() {
        "default" | "arrow" => "left_ptr",
        "text" => "xterm",
        "hand" => "pointer",
        "wait" => "watch",
        "busy" => "progress",
        "move" => "fleur",
        "crosshair" => "cross",
        "resize-horizontal" => "h_double_arrow",
        "resize-vertical" => "v_double_arrow",
        _ => role,
    }
}

#[cfg(target_os = "linux")]
fn xcursor(
    animation: &Animation,
    assets: &std::collections::HashMap<&str, &[u8]>,
) -> Result<Vec<u8>> {
    const IMAGE_TYPE: u32 = 0xfffd_0002;
    let mut frames = Vec::new();
    for frame in &animation.frames {
        let asset_name = frame
            .texture
            .strip_prefix("assets/")
            .context("La referencia de textura debe empezar con assets/")?;
        let bytes = assets
            .get(asset_name)
            .with_context(|| format!("No se encuentra {}", frame.texture))?;
        let image = decode_asset(bytes)?;
        let (width, height) = image.dimensions();
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            bail!(
                "La textura {} tiene dimensiones no compatibles.",
                frame.texture
            );
        }
        let mut pixels = Vec::with_capacity((width * height) as usize * 4);
        for pixel in image.pixels() {
            let [r, g, b, a] = pixel.0;
            // Xcursor serializa cada píxel como ARGB de 32 bits little-endian.
            pixels.extend_from_slice(&u32::from_be_bytes([a, r, g, b]).to_le_bytes());
        }
        frames.push((
            width,
            height,
            frame.hotspot_x.min(width - 1),
            frame.hotspot_y.min(height - 1),
            frame.duration_ms,
            pixels,
        ));
    }

    let table_bytes = frames.len() * 12;
    let payload_bytes = frames
        .iter()
        .map(|(_, _, _, _, _, pixels)| 36 + pixels.len())
        .sum::<usize>();
    let mut output = Vec::with_capacity(16 + table_bytes + payload_bytes);
    push_u32(&mut output, 0x7275_6358);
    push_u32(&mut output, 16);
    push_u32(&mut output, 1);
    push_u32(&mut output, frames.len() as u32);
    let mut offset = 16 + table_bytes;
    for (width, height, _, _, _, pixels) in &frames {
        push_u32(&mut output, IMAGE_TYPE);
        push_u32(&mut output, (*width).max(*height));
        push_u32(&mut output, offset as u32);
        offset += 36 + pixels.len();
    }
    for (width, height, hot_x, hot_y, delay, pixels) in frames {
        push_u32(&mut output, 36);
        push_u32(&mut output, IMAGE_TYPE);
        push_u32(&mut output, width.max(height));
        push_u32(&mut output, 1);
        push_u32(&mut output, width);
        push_u32(&mut output, height);
        push_u32(&mut output, hot_x);
        push_u32(&mut output, hot_y);
        push_u32(&mut output, delay);
        output.extend_from_slice(&pixels);
    }
    Ok(output)
}

#[cfg(target_os = "linux")]
fn push_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}

#[cfg(target_os = "windows")]
fn install_windows(theme: &Theme, destination: &std::path::Path, assets: &Assets) -> Result<()> {
    use std::collections::HashMap;
    let asset_map = assets
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect::<HashMap<_, _>>();
    std::fs::create_dir_all(destination)?;
    for cursor in &theme.cursors {
        let mut frames = Vec::new();
        for frame in &cursor.animation.frames {
            let asset_name = frame
                .texture
                .strip_prefix("assets/")
                .context("La referencia de textura debe empezar con assets/")?;
            let source = asset_map
                .get(asset_name)
                .with_context(|| format!("No se encuentra {}", frame.texture))?;
            frames.push((
                cursor_file(source, frame.hotspot_x, frame.hotspot_y)?,
                frame.duration_ms,
            ));
        }
        let filename = format!(
            "{}.{}",
            cursor.role,
            if frames.len() > 1 { "ani" } else { "cur" }
        );
        let data = if frames.len() > 1 {
            animated_cursor(&frames, cursor.animation.looped)
        } else {
            frames.remove(0).0
        };
        std::fs::write(destination.join(&filename), data)?;
        activate_windows_cursor(&cursor.role, &destination.join(filename))?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn cursor_file(bytes: &[u8], hot_x: u32, hot_y: u32) -> Result<Vec<u8>> {
    let image = decode_asset(bytes)?;
    let (width, height) = image.dimensions();
    let scale = (width.max(height) as f32 / 256.0).max(1.0);
    let image = if scale > 1.0 {
        image::imageops::resize(
            &image,
            (width as f32 / scale).round() as u32,
            (height as f32 / scale).round() as u32,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        image
    };
    let (width, height) = image.dimensions();
    let mut output = Vec::new();
    output.extend_from_slice(&[0, 0, 2, 0, 1, 0]);
    output.push(if width == 256 { 0 } else { width as u8 });
    output.push(if height == 256 { 0 } else { height as u8 });
    output.extend_from_slice(&[0, 0, 0, 0]);
    output
        .extend_from_slice(&((hot_x as f32 / scale).min((width - 1) as f32) as u16).to_le_bytes());
    output
        .extend_from_slice(&((hot_y as f32 / scale).min((height - 1) as f32) as u16).to_le_bytes());
    let pixel_bytes = width as usize * height as usize * 4;
    let mask_stride = (width as usize + 31) / 32 * 4;
    let resource_size = 40 + pixel_bytes + mask_stride * height as usize;
    output.extend_from_slice(&(resource_size as u32).to_le_bytes());
    output.extend_from_slice(&22u32.to_le_bytes());
    output.extend_from_slice(&40u32.to_le_bytes());
    output.extend_from_slice(&(width as i32).to_le_bytes());
    output.extend_from_slice(&((height * 2) as i32).to_le_bytes());
    output.extend_from_slice(&1u16.to_le_bytes());
    output.extend_from_slice(&32u16.to_le_bytes());
    output.extend_from_slice(&0u32.to_le_bytes());
    output.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    output.extend_from_slice(&[0; 16]);
    for y in (0..height).rev() {
        for x in 0..width {
            let pixel = image.get_pixel(x, y);
            let [r, g, b, a] = pixel.0;
            output.extend_from_slice(&[b, g, r, a]);
        }
    }
    output.resize(output.len() + mask_stride * height as usize, 0);
    Ok(output)
}

#[cfg(target_os = "windows")]
fn animated_cursor(frames: &[(Vec<u8>, u32)], _looped: bool) -> Vec<u8> {
    fn chunk(id: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut result = Vec::with_capacity(8 + data.len() + data.len() % 2);
        result.extend_from_slice(id);
        result.extend_from_slice(&(data.len() as u32).to_le_bytes());
        result.extend_from_slice(data);
        if data.len() % 2 != 0 {
            result.push(0);
        }
        result
    }
    let mut header = Vec::new();
    for value in [
        36u32,
        frames.len() as u32,
        frames.len() as u32,
        0,
        0,
        0,
        0,
        6,
        1,
    ] {
        header.extend_from_slice(&value.to_le_bytes());
    }
    // ANI es un contenedor RIFF: sus chunks rate y seq describen el tiempo y orden.
    let rates = frames
        .iter()
        .flat_map(|(_, duration)| ((*duration / 17).max(1)).to_le_bytes())
        .collect::<Vec<_>>();
    let sequence = (0..frames.len() as u32)
        .flat_map(u32::to_le_bytes)
        .collect::<Vec<_>>();
    let mut frame_list = b"fram".to_vec();
    for (frame, _) in frames {
        frame_list.extend(chunk(b"icon", frame));
    }
    let mut chunks = Vec::new();
    chunks.extend(chunk(b"anih", &header));
    chunks.extend(chunk(b"rate", &rates));
    chunks.extend(chunk(b"seq ", &sequence));
    chunks.extend(chunk(b"LIST", &frame_list));
    let mut result = b"RIFF".to_vec();
    result.extend_from_slice(&((chunks.len() + 4) as u32).to_le_bytes());
    result.extend_from_slice(b"ACON");
    result.extend(chunks);
    result
}

#[cfg(target_os = "windows")]
fn activate_windows_cursor(role: &str, path: &std::path::Path) -> Result<()> {
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt};
    use windows_sys::Win32::{
        System::Registry::{
            HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
            RegCreateKeyExW, RegSetValueExW,
        },
        UI::WindowsAndMessaging::{
            SPI_SETCURSORS, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
        },
    };
    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(Some(0)).collect()
    }
    let registry_name = match role.to_ascii_lowercase().as_str() {
        "default" | "arrow" | "left_ptr" => "Arrow",
        "help" => "Help",
        "appstarting" | "app-starting" | "progress" => "AppStarting",
        "wait" | "watch" => "Wait",
        "crosshair" | "cross" => "Crosshair",
        "text" | "ibeam" | "xterm" => "IBeam",
        "hand" | "link" | "pointer" => "Hand",
        "no" | "forbidden" => "No",
        "sizens" | "resize-vertical" => "SizeNS",
        "sizewe" | "resize-horizontal" => "SizeWE",
        "sizeall" | "move" => "SizeAll",
        _ => return Ok(()),
    };
    let key_path = wide(OsStr::new("Control Panel\\Cursors"));
    let name = wide(OsStr::new(registry_name));
    let value = wide(path.as_os_str());
    let mut key = std::ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key_path.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if status != 0 {
        bail!("No se pudo abrir la configuración de cursores de Windows ({status}).");
    }
    let status = unsafe {
        RegSetValueExW(
            key,
            name.as_ptr(),
            0,
            REG_SZ,
            value.as_ptr().cast(),
            (value.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(key) };
    if status != 0 {
        bail!("No se pudo registrar el cursor {} ({status}).", role);
    }
    let applied = unsafe {
        SystemParametersInfoW(
            SPI_SETCURSORS,
            0,
            std::ptr::null_mut(),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if applied == 0 {
        bail!("Windows no pudo activar el tema de cursor.");
    }
    Ok(())
}
