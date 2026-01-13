use std::io::Write;
extern crate nalgebra as na;

pub struct Image {
    pub aspect: f64,
    pub width: i32,
    pub height: i32,
    pub viewport_width: f64,
    pub viewport_height: f64,
    pub buf: Vec<u8>,
}

impl Image {
    pub fn new(aspect: f64, width: i32) -> Self {
        let aspect_height = width as f64 / aspect;
        Self {
            height: aspect_height as i32,
            aspect,
            width,
            viewport_width: 2.0,
            viewport_height: 2.0 / aspect,
            buf: Vec::new(),
        }
    }

    pub fn width_f64(&self) -> f64 {
        self.width as f64
    }

    pub fn height_f64(&self) -> f64 {
        self.height as f64
    }

    pub fn size(&self) -> na::Vector2<i32> {
        let image_size = na::Vector2::new(self.width, self.height);
        return image_size;
    }

    pub fn safe_size(&self) -> na::Vector2<i32> {
        let image_size = na::Vector2::new(self.width-1, self.height-1);
        return image_size;
    }

    /// write the ppm file header which includes the image size between the format and max color value
    pub fn write_header(&mut self) {
        let header_size = format!("{} {}\n", self.width, self.height);
        self.buf.clear();
        self.buf.write_all(b"P3\n").unwrap();
        self.buf.write_all(header_size.as_bytes()).unwrap();
        self.buf.write_all(b"255\n").unwrap();
    }

    fn pixelize(i: i32) -> i32 {
        let f = 255.999 * i as f64;
        return f as i32;
    }

    fn pixelize_f64(i: f64) -> i32 {
        let f = 255.99 * i;
        return f as i32;
    }

    pub fn write_pixel(&mut self, r: i32, g: i32, b: i32) {
        let ir = Self::pixelize(r);
        let ig = Self::pixelize(g);
        let ib = Self::pixelize(b);
        self.buf.write_all(format!("{} {} {}\n", ir, ig, ib).as_bytes()).unwrap();
    }

    pub fn write_f64_pixel(&mut self, r: f64, g: f64, b: f64) {
        let ir = Self::pixelize_f64(r);
        let ig = Self::pixelize_f64(g);
        let ib = Self::pixelize_f64(b);
        Self::write_pixel(self, ir, ig, ib);
    }

    pub fn save(&self, filename: &str) {
        std::fs::write(filename, &self.buf).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_image_write() {
        let mut img = Image::new(16.0/9.0, 400);
        img.write_header();
        for row in 0..img.height {
            for col in 0..img.width {
                let r = row as f64 / (img.width as f64 - 1.0);
                let g = col as f64 / (img.width as f64 - 1.0);
                let b = 0.0;
                img.write_f64_pixel(r, g, b);
            }
        }
        //img.save("output.ppm");

        //let reference = std::fs::read("output.ppm").unwrap();

        // compare img to reference
        //assert_eq!(reference.len(), img.buf.len());
        //assert_eq!(reference, img.buf);
    }
}
