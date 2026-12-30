use image::RgbaImage;

#[cfg(any(test, feature = "default-theme-generator"))]
const STATES: [(&str, [u8; 3]); 12] = [
    ("default", [60, 218, 227]),
    ("help", [182, 132, 255]),
    ("appstarting", [98, 164, 255]),
    ("wait", [255, 188, 80]),
    ("crosshair", [90, 229, 160]),
    ("text", [88, 206, 255]),
    ("hand", [255, 125, 193]),
    ("no", [255, 102, 119]),
    ("resize-vertical", [255, 202, 91]),
    ("resize-horizontal", [255, 202, 91]),
    ("move", [73, 222, 214]),
    ("busy", [255, 151, 92]),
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
    STATES
        .iter()
        .enumerate()
        .map(|(index, (role, color))| {
            let image = state_cursor(index, *color);
            let mut bytes = std::io::Cursor::new(Vec::new());
            image.write_to(&mut bytes, image::ImageFormat::Png)?;
            Ok((format!("{role}.png"), bytes.into_inner()))
        })
        .collect()
}

#[cfg(any(test, feature = "default-theme-generator"))]
pub fn default_state_roles() -> impl Iterator<Item = &'static str> {
    STATES.iter().map(|(role, _)| *role)
}

#[cfg(any(test, feature = "default-theme-generator"))]
fn state_cursor(index: usize, accent: [u8; 3]) -> RgbaImage {
    let scale = 0.5;
    let mut image = RgbaImage::new(64, 64);
    let outer = POINTER_OUTER.map(|(x, y)| (x * scale, y * scale));
    let inner = POINTER_INNER.map(|(x, y)| (x * scale, y * scale));
    draw_polygon(&mut image, &outer, [18, 24, 49], 1.0);
    draw_polygon(&mut image, &inner, [250, 252, 255], 1.0);
    draw_polygon(
        &mut image,
        &[(21.5, 32.5), (28.0, 44.5), (30.5, 43.0)],
        accent,
        1.0,
    );
    draw_circle(&mut image, 48.0, 16.0, 10.0, [18, 24, 49], 1.0);
    draw_circle(&mut image, 48.0, 16.0, 7.5, accent, 1.0);
    draw_state_mark(&mut image, index, 48.0, 16.0, 7.5);
    image
}

#[cfg(any(test, feature = "default-theme-generator"))]
fn draw_state_mark(image: &mut RgbaImage, index: usize, cx: f32, cy: f32, radius: f32) {
    let white = [255, 255, 255];
    match index {
        1 => {
            draw_line(image, cx - 1.8, cy - 3.0, cx + 1.2, cy - 3.0, 1.3, white);
            draw_line(image, cx + 1.2, cy - 3.0, cx + 1.4, cy, 1.3, white);
            draw_line(image, cx + 1.4, cy, cx, cy + 1.5, 1.3, white);
            draw_circle(image, cx, cy + 3.4, 0.8, white, 1.0);
        }
        2 | 11 => {
            draw_ring(image, cx, cy, radius * 0.62, 1.3, white);
            draw_line(image, cx, cy, cx, cy - 2.8, 1.2, white);
            draw_line(image, cx, cy, cx + 2.5, cy + 1.0, 1.2, white);
        }
        3 => {
            draw_ring(image, cx, cy, radius * 0.62, 1.3, white);
            draw_line(image, cx, cy, cx, cy - 2.7, 1.2, white);
            draw_line(image, cx, cy, cx + 2.3, cy + 1.6, 1.2, white);
        }
        4 => {
            draw_line(image, cx - 3.3, cy, cx + 3.3, cy, 1.4, white);
            draw_line(image, cx, cy - 3.3, cx, cy + 3.3, 1.4, white);
        }
        5 => draw_line(image, cx, cy - 3.8, cx, cy + 3.8, 2.0, white),
        6 => draw_circle(image, cx, cy, radius * 0.4, white, 1.0),
        7 => draw_line(image, cx - 3.1, cy + 3.1, cx + 3.1, cy - 3.1, 1.8, white),
        8 => {
            draw_line(image, cx, cy - 3.5, cx, cy + 3.5, 1.4, white);
            draw_line(image, cx - 2.3, cy - 1.5, cx, cy - 3.5, 1.4, white);
            draw_line(image, cx + 2.3, cy - 1.5, cx, cy - 3.5, 1.4, white);
            draw_line(image, cx - 2.3, cy + 1.5, cx, cy + 3.5, 1.4, white);
            draw_line(image, cx + 2.3, cy + 1.5, cx, cy + 3.5, 1.4, white);
        }
        9 => {
            draw_line(image, cx - 3.5, cy, cx + 3.5, cy, 1.4, white);
            draw_line(image, cx - 3.5, cy, cx - 1.5, cy - 2.2, 1.4, white);
            draw_line(image, cx - 3.5, cy, cx - 1.5, cy + 2.2, 1.4, white);
            draw_line(image, cx + 3.5, cy, cx + 1.5, cy - 2.2, 1.4, white);
            draw_line(image, cx + 3.5, cy, cx + 1.5, cy + 2.2, 1.4, white);
        }
        10 => {
            draw_line(image, cx - 3.0, cy, cx + 3.0, cy, 1.3, white);
            draw_line(image, cx, cy - 3.0, cx, cy + 3.0, 1.3, white);
            draw_line(image, cx - 3.0, cy, cx - 1.2, cy - 1.5, 1.3, white);
            draw_line(image, cx - 3.0, cy, cx - 1.2, cy + 1.5, 1.3, white);
            draw_line(image, cx + 3.0, cy, cx + 1.2, cy - 1.5, 1.3, white);
            draw_line(image, cx + 3.0, cy, cx + 1.2, cy + 1.5, 1.3, white);
        }
        _ => draw_circle(image, cx, cy, radius * 0.24, white, 1.0),
    }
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
        assert_eq!(default_state_roles().count(), 12);
        assert_eq!(default_assets().unwrap().len(), 12);
        assert!(app_icon().pixels().any(|pixel| pixel[3] > 0));
    }
}
