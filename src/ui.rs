use std::path::Path;

use eframe::egui;

use crate::{
    package::{self, Assets},
    platform,
    theme::{Animation, Cursor, Frame, Metadata, Theme, Transition},
};

const CURSOR_STATES: &[(&str, &str, &str)] = &[
    ("default", "Normal", "Puntero estándar"),
    ("help", "Ayuda", "Ayuda contextual"),
    ("appstarting", "Iniciando", "Aplicación iniciándose"),
    ("wait", "Ocupado", "Sistema ocupado"),
    ("crosshair", "Precisión", "Selección precisa"),
    ("text", "Texto", "Selección de texto"),
    ("hand", "Enlace", "Enlace o elemento interactivo"),
    ("no", "No permitido", "Acción no disponible"),
    (
        "resize-vertical",
        "Redimensionar vertical",
        "Ajuste vertical",
    ),
    (
        "resize-horizontal",
        "Redimensionar horizontal",
        "Ajuste horizontal",
    ),
    ("move", "Mover", "Mover elemento"),
    ("busy", "Procesando", "Trabajo en segundo plano"),
];

pub struct ThemeEditor {
    theme: Theme,
    metadata: Metadata,
    assets: Assets,
    selected_cursor: usize,
    selected_transition: Option<usize>,
    new_state: String,
    new_transition_target: String,
    preview_click_started: Option<f64>,
    status: String,
}

impl ThemeEditor {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (theme, metadata, assets) =
            match package::import_bytes(include_bytes!("../themes/Gatito-Negro.zip")) {
                Ok(theme) => theme,
                Err(error) => {
                    return Self {
                        theme: Theme::default(),
                        metadata: Metadata::default(),
                        assets: Vec::new(),
                        selected_cursor: 0,
                        selected_transition: None,
                        new_state: "help".to_owned(),
                        new_transition_target: "help".to_owned(),
                        preview_click_started: None,
                        status: format!("No se pudo cargar el tema de gato: {error:#}"),
                    };
                }
            };
        Self {
            theme,
            metadata,
            assets,
            selected_cursor: 0,
            selected_transition: None,
            new_state: "help".to_owned(),
            new_transition_target: "help".to_owned(),
            preview_click_started: None,
            status: "Michito Nocturno está listo: edítalo, instálalo o expórtalo.".to_owned(),
        }
    }

    fn open_theme(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Tema Mouse Anima", &["zip", "mousetheme"])
            .pick_file()
        else {
            return;
        };
        match package::import(&path) {
            Ok((theme, metadata, assets)) => {
                self.theme = theme;
                self.metadata = metadata;
                self.assets = assets;
                self.selected_cursor = 0;
                self.selected_transition = None;
                self.refresh_choices();
                self.status = format!("Tema abierto: {}", path.display());
            }
            Err(error) => self.status = format!("No se pudo abrir el tema: {error:#}"),
        }
    }

    fn export_theme(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Paquete de tema", &["zip"])
            .set_file_name(format!("{}.zip", file_slug(&self.metadata.name)))
            .save_file()
        else {
            return;
        };
        self.set_result(
            package::export(&path, &self.theme, &self.metadata, &self.assets)
                .map(|()| format!("Tema exportado: {}", path.display())),
        );
    }

    fn install_theme(&mut self) {
        #[cfg(target_os = "macos")]
        {
            self.status =
                "macOS permite exportar temas, pero no instalarlos como cursor del sistema."
                    .to_owned();
        }
        #[cfg(not(target_os = "macos"))]
        {
            let answer = rfd::MessageDialog::new()
                .set_title("Instalar tema de cursor")
                .set_description(
                    "Se instalará el tema en tu carpeta de usuario. En Windows se aplicarán los estados compatibles y en GNOME se intentará activar.",
                )
                .set_buttons(rfd::MessageButtons::YesNo)
                .show();
            if answer == rfd::MessageDialogResult::Yes {
                self.set_result(
                    platform::install(&self.theme, &self.metadata, &self.assets)
                        .map(|path| format!("Tema instalado en: {path}")),
                );
            }
        }
    }

    fn set_result(&mut self, result: anyhow::Result<String>) {
        self.status = match result {
            Ok(message) => message,
            Err(error) => format!("Error: {error:#}"),
        };
    }

    fn refresh_choices(&mut self) {
        if !self.state_exists(&self.new_state) {
            self.new_state = self.first_available_state();
        }
        if !self.state_exists(&self.new_transition_target) {
            self.new_transition_target = self.first_transition_target();
        }
    }

    fn state_exists(&self, role: &str) -> bool {
        self.theme.cursors.iter().any(|cursor| cursor.role == role)
    }

    fn first_available_state(&self) -> String {
        CURSOR_STATES
            .iter()
            .find(|(role, _, _)| !self.state_exists(role))
            .map_or_else(|| "default".to_owned(), |(role, _, _)| (*role).to_owned())
    }

    fn first_transition_target(&self) -> String {
        self.theme
            .cursors
            .iter()
            .find(|cursor| self.selected_cursor_role() != Some(cursor.role.as_str()))
            .map_or_else(|| "default".to_owned(), |cursor| cursor.role.clone())
    }

    fn selected_cursor_role(&self) -> Option<&str> {
        self.theme
            .cursors
            .get(self.selected_cursor)
            .map(|cursor| cursor.role.as_str())
    }

    fn add_state(&mut self) {
        let role = self.new_state.clone();
        if self.state_exists(&role) {
            return;
        }
        self.theme.cursors.push(Cursor {
            role: role.clone(),
            animation: Animation {
                frames: Vec::new(),
                looped: true,
            },
        });
        self.selected_cursor = self.theme.cursors.len() - 1;
        self.selected_transition = None;
        self.refresh_choices();
        self.status = format!(
            "Estado «{}» añadido. Elige una textura.",
            state_label(&role)
        );
    }

    fn remove_selected_state(&mut self) {
        if self.theme.cursors.len() <= 1 {
            self.status = "El tema necesita al menos un estado de cursor.".to_owned();
            return;
        }
        let role = self.theme.cursors[self.selected_cursor].role.clone();
        self.theme.cursors.remove(self.selected_cursor);
        self.theme
            .transitions
            .retain(|transition| transition.from != role && transition.to != role);
        self.selected_cursor = self.selected_cursor.min(self.theme.cursors.len() - 1);
        self.selected_transition = None;
        self.refresh_choices();
    }

    fn import_textures(&mut self) {
        let Some(paths) = rfd::FileDialog::new()
            .add_filter("Imágenes", &["png", "webp", "jpg", "jpeg", "bmp"])
            .pick_files()
        else {
            return;
        };
        let mut added = 0;
        for path in paths {
            match add_asset(&mut self.assets, &path) {
                Ok(_) => added += 1,
                Err(error) => self.status = format!("No se pudo añadir la imagen: {error:#}"),
            }
        }
        if added > 0 {
            self.status = format!("Se añadieron {added} textura(s) a la biblioteca.");
        }
    }

    fn assign_texture(&mut self, name: &str, as_frame: bool, transition: bool) {
        let Some(animation) = self.animation_mut(transition) else {
            return;
        };
        let texture = format!("assets/{name}");
        if as_frame {
            animation.frames.push(Frame {
                texture,
                duration_ms: 100,
                hotspot_x: 0,
                hotspot_y: 0,
            });
        } else {
            // Asignar la textura principal reemplaza la animación; los fotogramas
            // adicionales se agregan explícitamente con el botón correspondiente.
            let frame = Frame {
                texture,
                duration_ms: 100,
                hotspot_x: 0,
                hotspot_y: 0,
            };
            if let Some(first) = animation.frames.first_mut() {
                *first = frame;
                animation.frames.truncate(1);
            } else {
                animation.frames.push(frame);
            }
        }
        self.status = if transition {
            "Textura asignada a la transición.".to_owned()
        } else {
            "Textura asignada al estado.".to_owned()
        };
    }

    fn animation_mut(&mut self, transition: bool) -> Option<&mut Animation> {
        if transition {
            self.selected_transition
                .and_then(|index| self.theme.transitions.get_mut(index))
                .map(|transition| &mut transition.animation)
        } else {
            self.theme
                .cursors
                .get_mut(self.selected_cursor)
                .map(|cursor| &mut cursor.animation)
        }
    }

    fn add_transition(&mut self) {
        let Some(from) = self.selected_cursor_role().map(str::to_owned) else {
            return;
        };
        let to = self.new_transition_target.clone();
        if from == to {
            self.status = "Elige un estado de destino diferente.".to_owned();
            return;
        }
        if let Some(index) = self
            .theme
            .transitions
            .iter()
            .position(|transition| transition.from == from && transition.to == to)
        {
            self.selected_transition = Some(index);
            return;
        }
        self.theme.transitions.push(Transition {
            from: from.clone(),
            to: to.clone(),
            animation: Animation {
                frames: Vec::new(),
                looped: false,
            },
        });
        self.selected_transition = Some(self.theme.transitions.len() - 1);
        self.status = format!(
            "Transición {} → {} creada. Elige su textura.",
            state_label(&from),
            state_label(&to)
        );
    }
}

impl eframe::App for ThemeEditor {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|input| input.time);
        if ctx.input(|input| input.pointer.any_click()) {
            self.preview_click_started = Some(now);
        }
        let click_duration = self
            .theme
            .cursors
            .iter()
            .find(|cursor| cursor.role == "click")
            .map(|cursor| {
                cursor
                    .animation
                    .frames
                    .iter()
                    .map(|frame| f64::from(frame.duration_ms) / 1000.0)
                    .sum::<f64>()
            })
            .unwrap_or_default();
        let click_elapsed = self.preview_click_started.map(|started| now - started);
        let showing_click = click_elapsed.is_some_and(|elapsed| elapsed < click_duration);
        if !showing_click {
            self.preview_click_started = None;
        }
        let preview_animation = if showing_click {
            self.theme
                .cursors
                .iter()
                .find(|cursor| cursor.role == "click")
                .map(|cursor| &cursor.animation)
        } else {
            self.theme
                .cursors
                .get(self.selected_cursor)
                .map(|cursor| &cursor.animation)
        };
        let preview_elapsed = if showing_click {
            click_elapsed.unwrap_or_default()
        } else {
            now
        };
        let preview_frame = preview_animation
            .and_then(|animation| timed_frame(animation, preview_elapsed))
            .map(|(frame, delay)| {
                ctx.request_repaint_after(delay);
                frame.clone()
            });
        if showing_click {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                (click_duration - click_elapsed.unwrap_or_default()).max(0.0),
            ));
        }

        let mut visuals = egui::Visuals::dark();
        visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(52, 59, 72));
        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(64, 72, 88));
        ctx.set_visuals(visuals);
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(12.0, 10.0);
            style.spacing.button_padding = egui::vec2(14.0, 9.0);
            style.spacing.interact_size.y = 38.0;
        });
        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(25, 29, 38))
                    .inner_margin(egui::Margin::symmetric(20, 12)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Mouse Anima");
                        ui.label("Editor visual de temas de cursor");
                        ui.add_space(8.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.metadata.name)
                                .hint_text("Nombre del tema")
                                .desired_width(220.0),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_sized([100.0, 40.0], egui::Button::new("Nuevo tema"))
                            .clicked()
                        {
                            *self = Self::new_without_context();
                        }
                        if ui
                            .add_sized([100.0, 40.0], egui::Button::new("Abrir ZIP"))
                            .clicked()
                        {
                            self.open_theme();
                        }
                        #[cfg(not(target_os = "macos"))]
                        if ui
                            .add_sized([110.0, 40.0], egui::Button::new("Instalar"))
                            .clicked()
                        {
                            self.install_theme();
                        }
                        #[cfg(target_os = "macos")]
                        ui.add_enabled(false, egui::Button::new("Instalar (no disponible)"));
                        let export_button =
                            egui::Button::new(egui::RichText::new("Exportar tema").strong())
                                .fill(egui::Color32::from_rgb(58, 112, 218));
                        if ui.add_sized([140.0, 40.0], export_button).clicked() {
                            self.export_theme();
                        }
                    });
                });
            });

        egui::SidePanel::left("states")
            .resizable(false)
            .exact_width(224.0)
            .frame(
                egui::Frame::side_top_panel(ctx.style().as_ref())
                    .inner_margin(egui::Margin::symmetric(16, 18)),
            )
            .show(ctx, |ui| {
                ui.heading("Estados");
                ui.label("Elige qué hace el cursor");
                ui.add_space(10.0);
                let states = self
                    .theme
                    .cursors
                    .iter()
                    .map(|cursor| (cursor.role.clone(), cursor.animation.frames.len()))
                    .collect::<Vec<_>>();
                let mut selected_state = None;
                egui::ScrollArea::vertical()
                    .id_salt("cursor_states")
                    .max_height((ui.available_height() - 155.0).max(120.0))
                    .show(ui, |ui| {
                        for (index, (role, texture_count)) in states.iter().enumerate() {
                            let selected = self.selected_cursor == index;
                            let subtitle = if *texture_count == 0 {
                                "Falta textura".to_owned()
                            } else if *texture_count == 1 {
                                "1 textura".to_owned()
                            } else {
                                format!("{texture_count} fotogramas")
                            };
                            let response = ui.add_sized(
                                [ui.available_width(), 54.0],
                                egui::Button::new(egui::RichText::new(format!(
                                    "{}  {}\n     {}",
                                    if selected { "●" } else { "○" },
                                    state_label(role),
                                    subtitle
                                )))
                                .selected(selected),
                            );
                            if response.clicked() {
                                selected_state = Some(index);
                            }
                        }
                    });
                if let Some(index) = selected_state {
                    self.selected_cursor = index;
                    self.selected_transition = None;
                    self.refresh_choices();
                }
                ui.add_space(8.0);
                egui::ComboBox::from_id_salt("new_state")
                    .selected_text(format!("+ {}", state_label(&self.new_state)))
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for (role, label, _) in CURSOR_STATES {
                            if !self.state_exists(role) {
                                ui.selectable_value(
                                    &mut self.new_state,
                                    (*role).to_owned(),
                                    *label,
                                );
                            }
                        }
                    });
                if ui
                    .add_sized(
                        [ui.available_width(), 40.0],
                        egui::Button::new("＋  Añadir estado"),
                    )
                    .clicked()
                {
                    self.add_state();
                }
                ui.add_space(16.0);
                ui.collapsing("Detalles del tema", |ui| {
                    ui.label("Autor");
                    ui.text_edit_singleline(&mut self.metadata.author);
                    ui.label("Versión");
                    ui.text_edit_singleline(&mut self.metadata.version);
                    ui.label("Descripción");
                    ui.text_edit_multiline(&mut self.metadata.description);
                });
            });

        egui::SidePanel::right("textures")
            .resizable(true)
            .default_width(278.0)
            .width_range(240.0..=360.0)
            .frame(
                egui::Frame::side_top_panel(ctx.style().as_ref())
                    .inner_margin(egui::Margin::symmetric(16, 18)),
            )
            .show(ctx, |ui| {
                ui.heading("Texturas");
                ui.label("Selecciona una para el estado activo");
                ui.add_space(6.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 40.0],
                        egui::Button::new("＋  Importar imágenes"),
                    )
                    .clicked()
                {
                    self.import_textures();
                }
                ui.separator();
                if self.assets.is_empty() {
                    ui.add_space(12.0);
                    ui.label("Tu biblioteca está vacía.");
                    ui.label("Importa PNG, WebP o JPEG para asignar una textura.");
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let mut assign = None;
                    let mut add_frame = None;
                    for (name, bytes) in &self.assets {
                        let selected_texture = self
                            .active_animation()
                            .and_then(|animation| animation.frames.first())
                            .is_some_and(|frame| frame.texture == format!("assets/{name}"));
                        ui.group(|ui| {
                            if let Ok(image) = package::decode_asset(bytes) {
                                let color = egui::ColorImage::from_rgba_unmultiplied(
                                    [image.width() as usize, image.height() as usize],
                                    image.as_raw(),
                                );
                                let texture = ctx.load_texture(
                                    format!("asset-preview:{name}"),
                                    color,
                                    Default::default(),
                                );
                                ui.centered_and_justified(|ui| {
                                    ui.add(
                                        egui::Image::new(&texture)
                                            .max_width(128.0)
                                            .max_height(90.0),
                                    );
                                });
                            }
                            ui.label(name);
                            ui.vertical(|ui| {
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 36.0],
                                        egui::Button::new(if selected_texture {
                                            "✓  Asignada"
                                        } else {
                                            "Usar en estado activo"
                                        }),
                                    )
                                    .clicked()
                                {
                                    assign = Some(name.clone());
                                }
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 34.0],
                                        egui::Button::new("＋  Añadir fotograma"),
                                    )
                                    .clicked()
                                {
                                    add_frame = Some(name.clone());
                                }
                            });
                        });
                        ui.add_space(4.0);
                    }
                    if let Some(name) = assign {
                        self.assign_texture(&name, false, self.selected_transition.is_some());
                    }
                    if let Some(name) = add_frame {
                        self.assign_texture(&name, true, self.selected_transition.is_some());
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ctx.style().as_ref()).inner_margin(24.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if let Some(role) = self
                        .theme
                        .cursors
                        .get(self.selected_cursor)
                        .map(|cursor| cursor.role.clone())
                    {
                        let mut remove_state = false;
                        let mut import_more_textures = false;
                        ui.horizontal(|ui| {
                            ui.heading(state_label(&role));
                            ui.label(state_description(&role));
                            if role != "default" && ui.button("Quitar estado").clicked() {
                                remove_state = true;
                            }
                        });

                        ui.add_space(12.0);
                        ui.group(|ui| {
                            ui.set_min_height(192.0);
                            ui.centered_and_justified(|ui| {
                                if let Some(frame) = &preview_frame {
                                    if let Some(bytes) = self
                                        .assets
                                        .iter()
                                        .find(|(name, _)| frame.texture == format!("assets/{name}"))
                                        .map(|(_, bytes)| bytes)
                                    {
                                        if let Ok(image) = package::decode_asset(bytes) {
                                            let color = egui::ColorImage::from_rgba_unmultiplied(
                                                [image.width() as usize, image.height() as usize],
                                                image.as_raw(),
                                            );
                                            let texture = ctx.load_texture(
                                                "active-cursor-preview",
                                                color,
                                                Default::default(),
                                            );
                                            ui.add(
                                                egui::Image::new(&texture)
                                                    .max_width(180.0)
                                                    .max_height(150.0),
                                            );
                                        }
                                    } else {
                                        ui.label("La textura asignada no está disponible.");
                                    }
                                } else {
                                    ui.vertical_centered(|ui| {
                                        ui.label("◉");
                                        ui.label("Elige una textura de la biblioteca");
                                        if ui.button("Importar imágenes").clicked() {
                                            import_more_textures = true;
                                        }
                                    });
                                }
                            });
                        });
                        ui.label(if showing_click {
                            "¡Tap! La patita derecha está tocando."
                        } else {
                            "Haz clic en cualquier parte de la ventana para ver el toque."
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.checkbox(
                                &mut self.theme.cursors[self.selected_cursor].animation.looped,
                                "Repetir animación",
                            );
                            ui.label("Añade fotogramas desde la biblioteca para animar el cursor.");
                        });
                        for frame in &mut self.theme.cursors[self.selected_cursor].animation.frames
                        {
                            ui.horizontal(|ui| {
                                ui.label(&frame.texture);
                                ui.add(
                                    egui::DragValue::new(&mut frame.duration_ms)
                                        .range(1..=60_000)
                                        .suffix(" ms"),
                                );
                                ui.label("Punto activo X/Y");
                                ui.add(egui::DragValue::new(&mut frame.hotspot_x).range(0..=4095));
                                ui.add(egui::DragValue::new(&mut frame.hotspot_y).range(0..=4095));
                            });
                        }
                        if remove_state {
                            self.remove_selected_state();
                        }
                        if import_more_textures {
                            self.import_textures();
                        }
                    }

                    ui.add_space(22.0);
                    ui.separator();
                    ui.heading("Transiciones");
                    ui.label("Define qué textura aparece al cambiar a otro estado.");
                    ui.add_space(8.0);
                    let current_role = self.selected_cursor_role().unwrap_or_default().to_owned();
                    egui::Grid::new("transition_grid")
                        .num_columns(3)
                        .spacing([12.0, 8.0])
                        .show(ui, |ui| {
                            ui.strong("Al pasar a");
                            ui.strong("Textura de transición");
                            ui.strong("");
                            ui.end_row();
                            let transitions = self
                                .theme
                                .transitions
                                .iter()
                                .enumerate()
                                .filter(|(_, transition)| transition.from == current_role)
                                .map(|(index, transition)| {
                                    (
                                        index,
                                        transition.to.clone(),
                                        transition.animation.frames.len(),
                                    )
                                })
                                .collect::<Vec<_>>();
                            for (index, target, frame_count) in transitions {
                                ui.label(state_label(&target));
                                let response = ui.selectable_label(
                                    self.selected_transition == Some(index),
                                    if frame_count == 0 {
                                        "Elegir textura…".to_owned()
                                    } else {
                                        format!("{} fotograma(s)", frame_count)
                                    },
                                );
                                if response.clicked() {
                                    self.selected_transition = Some(index);
                                    self.refresh_choices();
                                }
                                if ui.small_button("Quitar").clicked() {
                                    self.theme.transitions.remove(index);
                                    self.selected_transition = None;
                                }
                                ui.end_row();
                            }
                            ui.label("Nueva transición");
                            egui::ComboBox::from_id_salt("transition_target")
                                .selected_text(state_label(&self.new_transition_target))
                                .show_ui(ui, |ui| {
                                    for cursor in &self.theme.cursors {
                                        if cursor.role != current_role {
                                            ui.selectable_value(
                                                &mut self.new_transition_target,
                                                cursor.role.clone(),
                                                state_label(&cursor.role),
                                            );
                                        }
                                    }
                                });
                            if ui.button("＋ Añadir").clicked() {
                                self.add_transition();
                            }
                            ui.end_row();
                        });

                    if let Some(index) = self.selected_transition {
                        if self
                            .theme
                            .transitions
                            .get(index)
                            .is_some_and(|transition| transition.from == current_role)
                        {
                            ui.add_space(8.0);
                            ui.group(|ui| {
                                ui.label("Elige una textura en la biblioteca de la derecha.");
                                ui.label(
                                    "Usar textura reemplaza el fotograma; + Fotograma la añade.",
                                );
                                if let Some(animation) = self
                                    .theme
                                    .transitions
                                    .get_mut(index)
                                    .map(|t| &mut t.animation)
                                {
                                    let mut remove_frame = None;
                                    for (frame_index, frame) in
                                        animation.frames.iter_mut().enumerate()
                                    {
                                        ui.horizontal(|ui| {
                                            ui.label(&frame.texture);
                                            ui.add(
                                                egui::DragValue::new(&mut frame.duration_ms)
                                                    .range(1..=60_000)
                                                    .suffix(" ms"),
                                            );
                                            if ui.small_button("Quitar").clicked() {
                                                remove_frame = Some(frame_index);
                                            }
                                        });
                                    }
                                    if let Some(frame_index) = remove_frame {
                                        animation.frames.remove(frame_index);
                                    }
                                }
                            });

                            egui::TopBottomPanel::bottom("status")
                                .frame(
                                    egui::Frame::new()
                                        .fill(egui::Color32::from_rgb(25, 29, 38))
                                        .inner_margin(egui::Margin::symmetric(20, 8)),
                                )
                                .show(ctx, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label("●");
                                        ui.label(&self.status);
                                    });
                                });
                        }
                    }
                });
            });
    }
}

impl ThemeEditor {
    fn new_without_context() -> Self {
        Self {
            theme: Theme::default(),
            metadata: Metadata::default(),
            assets: Vec::new(),
            selected_cursor: 0,
            selected_transition: None,
            new_state: "help".to_owned(),
            new_transition_target: "help".to_owned(),
            preview_click_started: None,
            status: "Tema nuevo. Selecciona un estado y asígnale una textura.".to_owned(),
        }
    }

    fn active_animation(&self) -> Option<&Animation> {
        if let Some(index) = self.selected_transition {
            self.theme
                .transitions
                .get(index)
                .map(|transition| &transition.animation)
        } else {
            self.theme
                .cursors
                .get(self.selected_cursor)
                .map(|cursor| &cursor.animation)
        }
    }
}

fn state_label(role: &str) -> &str {
    if role == "click" {
        return "Click · Patita";
    }
    CURSOR_STATES
        .iter()
        .find(|(state, _, _)| *state == role)
        .map_or(role, |(_, label, _)| *label)
}

fn state_description(role: &str) -> &str {
    if role == "click" {
        return "Secuencia de toque con la patita derecha";
    }
    CURSOR_STATES
        .iter()
        .find(|(state, _, _)| *state == role)
        .map_or("", |(_, _, description)| *description)
}

fn timed_frame(
    animation: &Animation,
    elapsed_seconds: f64,
) -> Option<(&Frame, std::time::Duration)> {
    let total_ms = animation
        .frames
        .iter()
        .map(|frame| u64::from(frame.duration_ms))
        .sum::<u64>();
    if total_ms == 0 {
        return None;
    }
    let elapsed_ms = (elapsed_seconds.max(0.0) * 1000.0) as u64;
    let mut position = if animation.looped {
        elapsed_ms % total_ms
    } else {
        elapsed_ms.min(total_ms.saturating_sub(1))
    };
    for frame in &animation.frames {
        let duration = u64::from(frame.duration_ms);
        if position < duration {
            return Some((frame, std::time::Duration::from_millis(duration - position)));
        }
        position -= duration;
    }
    None
}

fn add_asset(assets: &mut Assets, path: &Path) -> anyhow::Result<String> {
    let bytes = std::fs::read(path)?;
    package::decode_asset(&bytes)
        .map_err(|error| anyhow::anyhow!("Formato de imagen no válido: {error}"))?;
    let original = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| anyhow::anyhow!("El nombre de archivo no es válido"))?;
    let mut name = package::safe_asset_name(original)?;
    if assets.iter().any(|(existing, _)| existing == &name) {
        let file_path = Path::new(&name);
        let stem = file_path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("texture");
        let extension = file_path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("png");
        let mut suffix = 2;
        loop {
            let candidate = format!("{stem}-{suffix}.{extension}");
            if !assets.iter().any(|(existing, _)| existing == &candidate) {
                name = candidate;
                break;
            }
            suffix += 1;
        }
    }
    assets.push((name.clone(), bytes));
    Ok(name)
}

fn file_slug(name: &str) -> String {
    let slug = name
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
    if slug.is_empty() {
        "mi-tema".to_owned()
    } else {
        slug
    }
}
