extern crate nalgebra as na;
extern crate ppm;

fn main() {
    println!("Vektar smash!!");

    let mut img = ppm::Image::new(16.0/9.0, 400);
    img.write_header();
}
