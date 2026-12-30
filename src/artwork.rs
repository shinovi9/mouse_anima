use image::RgbaImage;

#[cfg(any(test, feature = "default-theme-generator"))]
const STATES: [&str; 12] = [
    "default",
    "help",
    "appstarting",
    "wait",
    "crosshair",
    "text",
    "hand",
    "no",
    "resize-vertical",
    "resize-horizontal",
    "move",
    "busy",
];

const POINTER_OUTER: [(f32, f32); 7] = [
    (33.0, 18.0),
    (82.0, 61.0),
    (60.0, 61.0),
    (75.0, 94.0),
    (57.0, 101.0),
    (43.0, 70.0),
    (29.0, 84.0),
];

const POINTER_INNER: [(f32, f32); 7] = [
    (39.0, 29.0),
    (69.0, 60.0),
    (55.0, 60.0),
    (68.0, 90.0),
    (60.0, 94.0),
    (45.0, 65.0),
    (36.0, 75.0),
];

pub fn app_icon() -> RgbaImage {
    let size = 128;
    let mut image = RgbaImage::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let distance = rounded_box_distance(px, py, 64.0, 64.0, 59.0, 24.0);
            let alpha = (0.5 - distance).clamp(0.0, 1.0);
            let t = ((px + py) / 256.0).clamp(0.0, 1.0);
            let color = mix([31, 51, 101], [92, 54, 158], t);
            blend_pixel(&mut image, x, y, color, alpha);
        }
    }

    draw_ring(&mut image, 67.0, 67.0, 43.0, 3.0, [73, 220, 226]);
    draw_ring(&mut image, 67.0, 67.0, 37.0, 1.0, [122, 114, 255]);
    draw_polygon(&mut image, &POINTER_OUTER, [18, 24, 49], 1.0);
    draw_polygon(&mut image, &POINTER_INNER, [250, 252, 255], 1.0);
    draw_polygon(
        &mut image,
        &[(43.0, 65.0), (56.0, 89.0), (61.0, 86.0)],
        [64, 207, 220],
        1.0,
    );
    draw_sparkle(&mut image, 96.0, 31.0, 8.0, [167, 248, 255]);
    draw_sparkle(&mut image, 104.0, 51.0, 4.0, [255, 211, 115]);
    image
}

#[cfg(any(test, feature = "default-theme-generator"))]
pub fn default_assets() -> anyhow::Result<Vec<(String, Vec<u8>)>> {
    default_state_roles()
        .flat_map(|role| default_animation(role))
        .enumerate()
        .map(|(index, (name, _))| {
            let role = STATES
                .iter()
                .copied()
                .chain(std::iter::once("click"))
                .find(|role| name == format!("{role}.png") || name.starts_with(&format!("{role}-")))
                .unwrap_or("default");
            let frame = name
                .strip_suffix(".png")
                .and_then(|stem| stem.rsplit('-').next())
                .and_then(|number| number.parse::<usize>().ok())
                .map_or(index, |number| number.saturating_sub(1));
            let image = cat_cursor(role, frame);
            let mut bytes = std::io::Cursor::new(Vec::new());
            image.write_to(&mut bytes, image::ImageFormat::Png)?;
            Ok((name, bytes.into_inner()))
        })
        .collect()
}

#[cfg(any(test, feature = "default-theme-generator"))]
pub fn default_state_roles() -> impl Iterator<Item = &'static str> {
    STATES.iter().copied().chain(std::iter::once("click"))
}

#[cfg(any(test, feature = "default-theme-generator"))]
pub fn default_animation(role: &str) -> Vec<(String, u32)> {
    let names = match role {
        "default" => (1..=6)
            .map(|frame| {
                (
                    format!("default-walk-{frame}.png"),
                    if frame == 6 { 100 } else { 190 },
                )
            })
            .collect(),
        "move" => (1..=6)
            .map(|frame| (format!("move-{frame}.png"), 160))
            .collect(),
        "wait" | "busy" => (1..=4)
            .map(|frame| (format!("{role}-{frame}.png"), 180))
            .collect(),
        "click" => vec![
            ("click-1.png".to_owned(), 90),
            ("click-2.png".to_owned(), 110),
            ("click-3.png".to_owned(), 150),
        ],
        _ => vec![(format!("{role}.png"), 100)],
    };
    names
}

#[cfg(any(test, feature = "default-theme-generator"))]
fn cat_cursor(role: &str, frame: usize) -> RgbaImage {
    let mut image = RgbaImage::new(128, 128);
    let bob = match frame % 4 {
        1 => -3.0,
        3 => 3.0,
        _ => 0.0,
    };
    let tail_sway = match frame % 4 {
        1 => -7.0,
        2 => 3.0,
        3 => 7.0,
        _ => 0.0,
    };
    let clicking = role == "click";
    let face_color = [39, 44, 53];
    let face_light = [53, 59, 69];
    let ear_pink = [112, 76, 91];
    let green = [114, 238, 151];
    let near_black = [13, 15, 20];
    let white = [250, 253, 247];

    draw_line(
        &mut image,
        39.0,
        79.0 + bob,
        24.0,
        84.0 + tail_sway,
        10.0,
        near_black,
    );
    draw_line(
        &mut image,
        24.0,
        84.0 + tail_sway,
        16.0,
        77.0 + tail_sway,
        10.0,
        near_black,
    );
    draw_line(
        &mut image,
        16.0,
        77.0 + tail_sway,
        18.0,
        68.0 + tail_sway,
        10.0,
        near_black,
    );
    draw_circle(&mut image, 48.0, 79.0 + bob, 25.0, near_black, 1.0);
    draw_circle(&mut image, 46.0, 78.0 + bob, 15.0, face_color, 1.0);

    let left_ear = [(24.0, 39.0 + bob), (22.0, 12.0 + bob), (45.0, 29.0 + bob)];
    let right_ear = [(55.0, 29.0 + bob), (81.0, 11.0 + bob), (75.0, 42.0 + bob)];
    draw_polygon(&mut image, &left_ear, near_black, 1.0);
    draw_polygon(&mut image, &right_ear, near_black, 1.0);
    draw_polygon(
        &mut image,
        &[(28.0, 32.0 + bob), (26.0, 19.0 + bob), (39.0, 30.0 + bob)],
        ear_pink,
        1.0,
    );
    draw_polygon(
        &mut image,
        &[(60.0, 30.0 + bob), (75.0, 19.0 + bob), (72.0, 34.0 + bob)],
        ear_pink,
        1.0,
    );
    draw_circle(&mut image, 49.0, 47.0 + bob, 29.0, near_black, 1.0);
    draw_circle(&mut image, 49.0, 50.0 + bob, 24.0, face_color, 1.0);
    draw_circle(&mut image, 49.0, 65.0 + bob, 11.0, face_light, 0.55);

    let blinking = (role == "default" && frame % 6 == 5)
        || ((role == "wait" || role == "busy") && frame % 4 == 3);
    if blinking {
        draw_line(&mut image, 34.0, 47.0 + bob, 43.0, 47.0 + bob, 3.0, green);
        draw_line(&mut image, 55.0, 47.0 + bob, 64.0, 47.0 + bob, 3.0, green);
    } else {
        for eye_x in [38.0, 60.0] {
            draw_circle(&mut image, eye_x, 47.0 + bob, 6.0, green, 1.0);
            draw_line(
                &mut image,
                eye_x,
                43.0 + bob,
                eye_x,
                51.0 + bob,
                2.0,
                near_black,
            );
            draw_circle(&mut image, eye_x - 2.0, 44.0 + bob, 1.4, white, 1.0);
        }
    }

    draw_polygon(
        &mut image,
        &[(47.0, 56.0 + bob), (53.0, 56.0 + bob), (50.0, 60.0 + bob)],
        ear_pink,
        1.0,
    );
    draw_line(&mut image, 50.0, 60.0 + bob, 46.0, 63.0 + bob, 1.5, white);
    draw_line(&mut image, 50.0, 60.0 + bob, 54.0, 63.0 + bob, 1.5, white);

    for (x1, y1, x2, y2) in [
        (29.0, 56.0 + bob, 10.0, 51.0 + bob),
        (29.0, 62.0 + bob, 8.0, 63.0 + bob),
        (70.0, 56.0 + bob, 89.0, 51.0 + bob),
        (70.0, 62.0 + bob, 91.0, 64.0 + bob),
    ] {
        draw_line(&mut image, x1, y1, x2, y2, 1.5, [146, 151, 158]);
    }

    let (arm_x, arm_y, paw_x, paw_y) = if clicking {
        match frame % 3 {
            0 => (69.0, 77.0 + bob, 88.0, 91.0 + bob),
            1 => (79.0, 92.0, 96.0, 104.0),
            _ => (78.0, 87.0, 94.0, 99.0),
        }
    } else {
        (73.0, 80.0 + bob, 93.0, 96.0 + bob)
    };
    draw_line(&mut image, 62.0, 68.0 + bob, arm_x, arm_y, 15.0, near_black);
    draw_line(&mut image, 63.0, 67.0 + bob, arm_x, arm_y, 9.0, face_color);
    draw_circle(&mut image, paw_x, paw_y, 11.0, near_black, 1.0);
    draw_circle(&mut image, paw_x - 1.0, paw_y - 1.0, 7.8, face_color, 1.0);
    for toe in 0..3 {
        draw_circle(
            &mut image,
            paw_x - 4.0 + toe as f32 * 4.0,
            paw_y + 7.0,
            2.0,
            face_color,
            1.0,
        );
    }
    if clicking && frame % 3 == 2 {
        draw_line(&mut image, 106.0, 94.0, 111.0, 90.0, 2.0, green);
        draw_line(&mut image, 108.0, 102.0, 114.0, 102.0, 2.0, green);
    }

    if role == "no" {
        draw_ring(&mut image, 98.0, 27.0, 9.0, 3.0, [255, 104, 119]);
        draw_line(&mut image, 91.0, 34.0, 105.0, 20.0, 3.0, [255, 104, 119]);
    } else if role == "help" {
        draw_circle(&mut image, 99.0, 26.0, 8.0, [182, 132, 255], 1.0);
        draw_line(&mut image, 96.0, 23.0, 100.0, 23.0, 2.0, white);
        draw_line(&mut image, 100.0, 23.0, 100.0, 26.0, 2.0, white);
        draw_line(&mut image, 100.0, 26.0, 98.0, 28.0, 2.0, white);
        draw_circle(&mut image, 98.0, 31.0, 1.0, white, 1.0);
    }
    image
}

fn draw_polygon(image: &mut RgbaImage, points: &[(f32, f32)], color: [u8; 3], scale: f32) {
    if points.len() < 3 {
        return;
    }
    let min_x = points
        .iter()
        .map(|(x, _)| *x)
        .fold(f32::MAX, f32::min)
        .floor() as i32;
    let min_y = points
        .iter()
        .map(|(_, y)| *y)
        .fold(f32::MAX, f32::min)
        .floor() as i32;
    let max_x = points
        .iter()
        .map(|(x, _)| *x)
        .fold(f32::MIN, f32::max)
        .ceil() as i32;
    let max_y = points
        .iter()
        .map(|(_, y)| *y)
        .fold(f32::MIN, f32::max)
        .ceil() as i32;
    for y in min_y.max(0)..max_y.min(image.height() as i32) {
        for x in min_x.max(0)..max_x.min(image.width() as i32) {
            let mut covered = 0.0;
            // Cuatro muestras por píxel suavizan los bordes de los cursores pequeños.
            for sy in 0..2 {
                for sx in 0..2 {
                    if point_in_polygon(
                        x as f32 + (sx as f32 + 0.5) / 2.0,
                        y as f32 + (sy as f32 + 0.5) / 2.0,
                        points,
                    ) {
                        covered += 0.25;
                    }
                }
            }
            blend_pixel(image, x as u32, y as u32, color, covered * scale);
        }
    }
}

fn point_in_polygon(x: f32, y: f32, points: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut previous = points.len() - 1;
    for current in 0..points.len() {
        let (xi, yi) = points[current];
        let (xj, yj) = points[previous];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        previous = current;
    }
    inside
}

#[cfg(any(test, feature = "default-theme-generator"))]
fn draw_circle(image: &mut RgbaImage, cx: f32, cy: f32, radius: f32, color: [u8; 3], alpha: f32) {
    let range = radius.ceil() as i32 + 1;
    for y in (cy as i32 - range).max(0)..(cy as i32 + range + 1).min(image.height() as i32) {
        for x in (cx as i32 - range).max(0)..(cx as i32 + range + 1).min(image.width() as i32) {
            let distance = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let coverage = (radius + 0.5 - distance).clamp(0.0, 1.0) * alpha;
            blend_pixel(image, x as u32, y as u32, color, coverage);
        }
    }
}

#[cfg(any(test, feature = "default-theme-generator"))]
fn draw_line(
    image: &mut RgbaImage,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    width: f32,
    color: [u8; 3],
) {
    let padding = width / 2.0 + 1.0;
    let min_x = (x1.min(x2) - padding).floor().max(0.0) as u32;
    let min_y = (y1.min(y2) - padding).floor().max(0.0) as u32;
    let max_x = (x1.max(x2) + padding).ceil().min(image.width() as f32) as u32;
    let max_y = (y1.max(y2) + padding).ceil().min(image.height() as f32) as u32;
    let dx = x2 - x1;
    let dy = y2 - y1;
    let length_squared = dx * dx + dy * dy;
    for y in min_y..max_y {
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let t = if length_squared == 0.0 {
                0.0
            } else {
                (((px - x1) * dx + (py - y1) * dy) / length_squared).clamp(0.0, 1.0)
            };
            let distance = ((px - (x1 + t * dx)).powi(2) + (py - (y1 + t * dy)).powi(2)).sqrt();
            blend_pixel(
                image,
                x,
                y,
                color,
                (width / 2.0 + 0.5 - distance).clamp(0.0, 1.0),
            );
        }
    }
}

fn draw_ring(image: &mut RgbaImage, cx: f32, cy: f32, radius: f32, width: f32, color: [u8; 3]) {
    let padding = radius + width;
    for y in (cy - padding).floor().max(0.0) as u32
        ..(cy + padding).ceil().min(image.height() as f32) as u32
    {
        for x in (cx - padding).floor().max(0.0) as u32
            ..(cx + padding).ceil().min(image.width() as f32) as u32
        {
            let distance = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let coverage = (width / 2.0 + 0.5 - (distance - radius).abs()).clamp(0.0, 1.0);
            blend_pixel(image, x, y, color, coverage);
        }
    }
}

fn draw_sparkle(image: &mut RgbaImage, cx: f32, cy: f32, size: f32, color: [u8; 3]) {
    draw_polygon(
        image,
        &[
            (cx, cy - size),
            (cx + size * 0.2, cy - size * 0.2),
            (cx + size, cy),
            (cx + size * 0.2, cy + size * 0.2),
            (cx, cy + size),
            (cx - size * 0.2, cy + size * 0.2),
            (cx - size, cy),
            (cx - size * 0.2, cy - size * 0.2),
        ],
        color,
        1.0,
    );
}

fn rounded_box_distance(x: f32, y: f32, cx: f32, cy: f32, half: f32, radius: f32) -> f32 {
    let qx = (x - cx).abs() - (half - radius);
    let qy = (y - cy).abs() - (half - radius);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
}

fn blend_pixel(image: &mut RgbaImage, x: u32, y: u32, color: [u8; 3], coverage: f32) {
    if coverage <= 0.0 || x >= image.width() || y >= image.height() {
        return;
    }
    let source_alpha = coverage.clamp(0.0, 1.0);
    let pixel = image.get_pixel_mut(x, y);
    let destination_alpha = f32::from(pixel[3]) / 255.0;
    let output_alpha = source_alpha + destination_alpha * (1.0 - source_alpha);
    for (channel, source) in color.iter().enumerate() {
        let destination = f32::from(pixel[channel]) / 255.0;
        let source = f32::from(*source) / 255.0;
        pixel[channel] = (((source * source_alpha
            + destination * destination_alpha * (1.0 - source_alpha))
            / output_alpha)
            * 255.0)
            .round() as u8;
    }
    pixel[3] = (output_alpha * 255.0).round() as u8;
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|index| {
        (f32::from(a[index]) * (1.0 - t) + f32::from(b[index]) * t).round() as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_artwork_has_all_states_and_visible_icon() {
        assert_eq!(default_state_roles().count(), 13);
        assert_eq!(default_assets().unwrap().len(), 31);
        assert!(app_icon().pixels().any(|pixel| pixel[3] > 0));
    }

    #[test]
    fn cat_animations_have_distinct_poses() {
        assert_ne!(cat_cursor("default", 0), cat_cursor("default", 1));
        assert_ne!(cat_cursor("click", 0), cat_cursor("click", 1));
        assert_ne!(cat_cursor("click", 1), cat_cursor("click", 2));
    }
}
