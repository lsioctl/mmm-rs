extern crate nalgebra as na;

use na::SMatrix;

// Statically sized and statically allocated 2x3 matrix using 64-bit floats.
type MatrixA = SMatrix<f64, 24, 28>;
type MatrixB = SMatrix<f64, 28, 29>;
type MatrixC = SMatrix<f64, 24, 29>;

fn mat_mul(m1: MatrixA, m2: MatrixB) -> MatrixC { 
    m1 * m2
}

fn manual_mat_mul(m1: MatrixA, m2: MatrixB) -> MatrixC {
    let mut result = MatrixC::zeros();

    for row in 0..25 {
        for col in 0..30 {
            for inner in 0..29 {
                result[(row, col)] += m1[(row, inner)] * m2[(inner, col)];
            }
        }
    }

    result
}


fn main() {

    let m1 = MatrixA::new_random();
    let m2 = MatrixB::new_random();

    let m3 = mat_mul(m1, m2);

    let m4 = manual_mat_mul(m1, m2);

    println!("{:?}", m3);
    println!("{:?}", m4);
}
