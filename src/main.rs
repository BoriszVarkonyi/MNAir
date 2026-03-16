use nalgebra::DMatrix;

mod data;

fn main() {
    let a = DMatrix::from_row_slice(3, 3, &[2.0, -1.0, -2.0, -4.0, 6.0, 3.0, -4.0, -2.0, 8.0]);

    let lu = a.lu(); // Maga az LU dekomp. itt történik
    let l = lu.l();
    let u = lu.u();

    println!("L = {}", l);
    println!("U = {}", u);
}
