use serde::{Deserialize, Serialize};

pub const THEME_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Theme {
    pub format_version: u32,
    pub cursors: Vec<Cursor>,
    #[serde(default)]
    pub transitions: Vec<Transition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cursor {
    pub role: String,
    pub animation: Animation,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Animation {
    pub frames: Vec<Frame>,
    #[serde(default)]
    pub looped: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Frame {
    pub texture: String,
    pub duration_ms: u32,
    pub hotspot_x: u32,
    pub hotspot_y: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Transition {
    pub from: String,
    pub to: String,
    pub animation: Animation,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metadata {
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            format_version: THEME_FORMAT_VERSION,
            cursors: vec![Cursor {
                role: "default".to_owned(),
                animation: Animation {
                    frames: Vec::new(),
                    looped: true,
                },
            }],
            transitions: Vec::new(),
        }
    }
}

impl Default for Metadata {
    fn default() -> Self {
        Self {
            name: "Mi tema".to_owned(),
            author: String::new(),
            version: "1.0.0".to_owned(),
            description: String::new(),
        }
    }
}

impl Theme {
    pub fn validate(&self, metadata: &Metadata, assets: &[String]) -> Result<(), String> {
        if self.format_version != THEME_FORMAT_VERSION {
            return Err(format!(
                "Versión de formato no compatible: {}",
                self.format_version
            ));
        }
        if metadata.name.trim().is_empty() {
            return Err("El tema necesita un nombre.".to_owned());
        }
        if self.cursors.is_empty() {
            return Err("El tema debe contener al menos un cursor.".to_owned());
        }

        let mut roles = std::collections::HashSet::new();
        for cursor in &self.cursors {
            if cursor.role.is_empty()
                || cursor.role == "."
                || cursor.role == ".."
                || !cursor
                    .role
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
            {
                return Err(format!("Nombre de rol no válido: {}", cursor.role));
            }
            if !roles.insert(cursor.role.to_ascii_lowercase()) {
                return Err(format!("El rol {} está repetido.", cursor.role));
            }
            validate_animation(&cursor.role, &cursor.animation, assets)?;
        }
        for transition in &self.transitions {
            if transition.from.trim().is_empty() || transition.to.trim().is_empty() {
                return Err("Las transiciones necesitan roles de origen y destino.".to_owned());
            }
            validate_animation(
                &format!("transición {} → {}", transition.from, transition.to),
                &transition.animation,
                assets,
            )?;
        }
        Ok(())
    }
}

fn validate_animation(label: &str, animation: &Animation, assets: &[String]) -> Result<(), String> {
    if label.trim().is_empty() {
        return Err("Los cursores y transiciones necesitan un nombre.".to_owned());
    }
    if animation.frames.is_empty() {
        return Err(format!("{label}: agrega al menos una textura."));
    }
    for frame in &animation.frames {
        if frame.duration_ms == 0 {
            return Err(format!(
                "{label}: la duración del fotograma debe ser mayor que cero."
            ));
        }
        if !frame.texture.starts_with("assets/")
            || !assets.iter().any(|asset| asset == &frame.texture)
        {
            return Err(format!(
                "{label}: no se encuentra la textura {}.",
                frame.texture
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_frames_and_assets() {
        let mut theme = Theme::default();
        let metadata = Metadata::default();
        assert!(theme.validate(&metadata, &[]).is_err());

        theme.cursors[0].animation.frames.push(Frame {
            texture: "assets/missing.png".to_owned(),
            duration_ms: 100,
            hotspot_x: 0,
            hotspot_y: 0,
        });
        assert!(
            theme
                .validate(&metadata, &[])
                .unwrap_err()
                .contains("no se encuentra")
        );
    }
}
