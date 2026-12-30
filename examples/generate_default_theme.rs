#[path = "../src/artwork.rs"]
mod artwork;
#[path = "../src/package.rs"]
mod package;
#[path = "../src/theme.rs"]
mod theme;

use anyhow::Result;
use theme::{Animation, Cursor, Frame, Metadata, THEME_FORMAT_VERSION, Theme, Transition};

fn main() -> Result<()> {
    let assets = artwork::default_assets()?;
    let asset_map = assets
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect::<std::collections::HashMap<_, _>>();
    let roles = artwork::default_state_roles().collect::<Vec<_>>();
    let cursors = roles
        .iter()
        .map(|role| Cursor {
            role: (*role).to_owned(),
            animation: Animation {
                frames: artwork::default_animation(role)
                    .into_iter()
                    .map(|(texture, duration)| frame(texture, duration))
                    .collect(),
                looped: *role != "click",
            },
        })
        .collect();
    // Cada par dirigido tiene su propia transición; A → B no implica B → A.
    let transitions = roles
        .iter()
        .flat_map(|from| {
            roles
                .iter()
                .filter(move |to| *to != from)
                .map(move |to| Transition {
                    from: (*from).to_owned(),
                    to: (*to).to_owned(),
                    animation: Animation {
                        frames: transition_frames(from, to),
                        looped: false,
                    },
                })
        })
        .collect();
    let theme = Theme {
        format_version: THEME_FORMAT_VERSION,
        cursors,
        transitions,
    };
    let metadata = Metadata {
        name: "Michito Nocturno".to_owned(),
        author: "Mouse Anima".to_owned(),
        version: "1.0.0".to_owned(),
        description: "Un gatito negro redondito con ojos verdes. Camina suavemente, parpadea y toca con su patita derecha en la animación de clic.".to_owned(),
    };

    let icon = artwork::app_icon();
    std::fs::create_dir_all("assets/brand")?;
    icon.save("assets/brand/mouse-anima-icon.png")?;
    std::fs::create_dir_all("themes")?;
    let path = std::path::Path::new("themes/Gatito-Negro.zip");
    package::export(path, &theme, &metadata, &assets)?;
    let (checked_theme, _, _) = package::import(path)?;
    anyhow::ensure!(
        checked_theme.cursors.len() == theme.cursors.len()
            && checked_theme.transitions.len() == theme.transitions.len(),
        "El paquete de tema generado no pasó la validación de ida y vuelta."
    );
    let zip_bytes = std::fs::read(path)?;
    package::import_bytes(&zip_bytes)?;
    println!(
        "Tema generado: themes/Gatito-Negro.zip ({} estados, {} transiciones, {} texturas).",
        theme.cursors.len(),
        theme.transitions.len(),
        asset_map.len()
    );
    Ok(())
}

fn transition_frames(from: &str, to: &str) -> Vec<Frame> {
    let frames = if to == "click" || from == "click" {
        let mut frames = artwork::default_animation("click");
        if from == "click" {
            frames.reverse();
        }
        frames
    } else {
        vec![
            artwork::default_animation(from)[0].clone(),
            artwork::default_animation(to)[0].clone(),
        ]
    };
    frames
        .into_iter()
        .map(|(texture, duration)| frame(texture, duration))
        .collect()
}

fn frame(texture: String, duration_ms: u32) -> Frame {
    Frame {
        texture: format!("assets/{texture}"),
        duration_ms,
        hotspot_x: 95,
        hotspot_y: 99,
    }
}
