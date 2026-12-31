// Чистая отрисовка иконки приложения (без внешних зависимостей).
// Подключается через `include!` и в `src/icons.rs` (окно/трей), и в `build.rs`
// (ресурс `.ico` для исполняемого файла), чтобы арт был один на всё.

fn sd_round_rect(px: f32, py: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = px.abs() - (hx - r);
    let qy = py.abs() - (hy - r);
    let ax = qx.max(0.0);
    let ay = qy.max(0.0);
    (ax * ax + ay * ay).sqrt() + qx.max(qy).min(0.0) - r
}

fn in_rotated_ellipse(u: f32, v: f32, cx: f32, cy: f32, rx: f32, ry: f32, deg: f32) -> bool {
    let a = deg.to_radians();
    let dx = u - cx;
    let dy = v - cy;
    let x = dx * a.cos() + dy * a.sin();
    let y = -dx * a.sin() + dy * a.cos();
    (x * x) / (rx * rx) + (y * y) / (ry * ry) <= 1.0
}

fn in_note(u: f32, v: f32) -> bool {
    // Две головки нот.
    if in_rotated_ellipse(u, v, 0.335, 0.70, 0.115, 0.088, -20.0) {
        return true;
    }
    if in_rotated_ellipse(u, v, 0.68, 0.615, 0.115, 0.088, -20.0) {
        return true;
    }
    // Штили.
    if (0.435..=0.495).contains(&u) && (0.25..=0.70).contains(&v) {
        return true;
    }
    if (0.775..=0.835).contains(&u) && (0.17..=0.615).contains(&v) {
        return true;
    }
    // Перекладина.
    if (0.435..=0.835).contains(&u) {
        let top = 0.25 - (u - 0.435) * (0.08 / 0.40);
        if v >= top && v <= top + 0.10 {
            return true;
        }
    }
    false
}

/// RGBA-иконка `size`x`size` (премультиплицированная альфа): синий скруглённый
/// квадрат с белой нотой.
#[allow(dead_code)]
pub fn make_icon_rgba(size: usize) -> Vec<u8> {
    let mut out = vec![0u8; size * size * 4];
    let ss = 4usize;
    let blue = (0u8, 119u8, 255u8);
    for y in 0..size {
        for x in 0..size {
            let mut r_acc = 0u32;
            let mut g_acc = 0u32;
            let mut b_acc = 0u32;
            let mut a_acc = 0u32;
            for sy in 0..ss {
                for sx in 0..ss {
                    let u = (x as f32 + (sx as f32 + 0.5) / ss as f32) / size as f32;
                    let v = (y as f32 + (sy as f32 + 0.5) / ss as f32) / size as f32;
                    let sd = sd_round_rect(u - 0.5, v - 0.5, 0.47, 0.47, 0.23);
                    if sd <= 0.0 {
                        let (cr, cg, cb) = if in_note(u, v) { (255u8, 255u8, 255u8) } else { blue };
                        r_acc += cr as u32;
                        g_acc += cg as u32;
                        b_acc += cb as u32;
                        a_acc += 255;
                    }
                }
            }
            let n = (ss * ss) as u32;
            let idx = (y * size + x) * 4;
            let alpha = a_acc / n;
            if alpha > 0 {
                out[idx] = (r_acc / n) as u8;
                out[idx + 1] = (g_acc / n) as u8;
                out[idx + 2] = (b_acc / n) as u8;
                out[idx + 3] = alpha as u8;
            }
        }
    }
    out
}

/// Одна иконка ICO в виде 32-битного BMP-образа (BITMAPINFOHEADER + пиксели
/// снизу вверх BGRA + AND-маска).
fn ico_image(size: usize, rgba: &[u8]) -> Vec<u8> {
    let row_bytes = size * 4;
    let mask_row = (size + 31) / 32 * 4;
    let mask_bytes = mask_row * size;
    let mut img = Vec::with_capacity(40 + row_bytes * size + mask_bytes);
    // BITMAPINFOHEADER
    img.extend_from_slice(&40u32.to_le_bytes());
    img.extend_from_slice(&(size as i32).to_le_bytes());
    img.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    img.extend_from_slice(&1u16.to_le_bytes());
    img.extend_from_slice(&32u16.to_le_bytes());
    img.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    img.extend_from_slice(&((row_bytes * size) as u32).to_le_bytes());
    img.extend_from_slice(&[0u8; 16]); // печать, размеры, палитра
    // Пиксели: снизу вверх, BGRA, альфа прямая (не премультиплицированная).
    for y in (0..size).rev() {
        for x in 0..size {
            let i = (y * size + x) * 4;
            let (r, g, b, a) = (rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]);
            let (r, g, b) = if a > 0 && a < 255 {
                let un = |c: u8| ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
                (un(r), un(g), un(b))
            } else {
                (r, g, b)
            };
            img.extend_from_slice(&[b, g, r, a]);
        }
    }
    // AND-маска: 1 = прозрачный пиксель, строки снизу вверх, выравнивание по 4 байтам.
    for y in (0..size).rev() {
        let mut row = vec![0u8; mask_row];
        for x in 0..size {
            if rgba[(y * size + x) * 4 + 3] == 0 {
                row[x / 8] |= 1 << (7 - (x % 8));
            }
        }
        img.extend_from_slice(&row);
    }
    img
}

/// Многоразмерный `.ico` (16–256 px) для ресурса исполняемого файла.
#[allow(dead_code)]
pub fn make_ico() -> Vec<u8> {
    const SIZES: [usize; 7] = [16, 24, 32, 48, 64, 128, 256];
    let images: Vec<(usize, Vec<u8>)> = SIZES
        .iter()
        .map(|&s| (s, ico_image(s, &make_icon_rgba(s))))
        .collect();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, img) in &images {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0); // цветов в палитре
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(img.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for (_, img) in &images {
        out.extend_from_slice(img);
    }
    out
}
