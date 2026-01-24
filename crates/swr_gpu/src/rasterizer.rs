use crate::image::Image;

pub fn rasterize_triangle(image: &mut Image, vertices: [(f32, f32); 3], color: [u8; 4]) {
    let [(x0, y0), (x1, y1), (x2, y2)] = vertices;

    // Bounding box
    let min_x = x0.min(x1).min(x2).max(0.0) as u32;
    let max_x = x0.max(x1).max(x2).min(image.extent.width as f32 - 1.0) as u32;
    let min_y = y0.min(y1).min(y2).max(0.0) as u32;
    let max_y = y0.max(y1).max(y2).min(image.extent.height as f32 - 1.0) as u32;

    // Edge function: positive if point is on the left side of edge
    fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
        (px - ax) * (by - ay) - (py - ay) * (bx - ax)
    }

    // Check every pixel in bounding box
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5; // pixel center
            let py = y as f32 + 0.5;

            let e0 = edge(x0, y0, x1, y1, px, py);
            let e1 = edge(x1, y1, x2, y2, px, py);
            let e2 = edge(x2, y2, x0, y0, px, py);

            // Inside if all edges have same sign
            if (e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0) || (e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0) {
                image.put_pixel(x, y, color);
            }
        }
    }
}
