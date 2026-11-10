use nalgebra::{DMatrix, DVector};
use rand::random;

use crate::TOLERANCE;

pub fn step_vec(v: &mut DVector<u8>, m: &DMatrix<f32>) {
    let transfer: DVector<f32> = m.transpose() * v.map(|x| x as f32);
    let rand: f32 = random();

    for item in v.iter_mut() {
        *item = 0;
    }

    if let Err(i) = transfer.as_slice().binary_search_by(|&val| {
        if val >= rand {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Less
        }
    }) {
        if i < transfer.len() {
            v[i] = 1;
        }
    }
    println!("{rand:?}, {v:?}")
}

pub fn get_steady_state(m: &DMatrix<f32>) -> DVector<f32> {
    let mut v: DVector<f32> = DVector::from_element(m.nrows(), 0.);
    v[0] = 1.;
    let m_t = m.transpose();
    let tol: f32 = (0.1f32).powi(TOLERANCE as i32);
    for _ in 1..(10e5 as u32) {
        let v_n = &m_t * &v;
        let dv = &v - &v_n;
        if dv.amax() < tol {
            v = v_n;
            break;
        }
        v = v_n;
    }
    v
}
