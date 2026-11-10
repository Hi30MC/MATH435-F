use std::collections::HashMap;

use nalgebra::{DMatrix, DVector};
use rand::random;

use crate::{TOLERANCE, data_parse::cumsum_rows};

pub fn step_vec(s: usize, m: &DMatrix<f32>) -> usize {
    let mut v = DVector::zeros(m.nrows());
    v[s] = 1.;
    let transfer: DVector<f32> = m.transpose() * v;
    let rand: f32 = random();

    match transfer.as_slice().binary_search_by(|&val| {
        if val >= rand {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Less
        }
    }) {
        Ok(i) => i,
        Err(i) => i,
    }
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

pub fn gen_sequence(m: &DMatrix<f32>, steps: u32) -> Vec<usize> {
    let mut v: Vec<usize> = Vec::new();
    let mut s: usize = 0;
    let m_cs = cumsum_rows(m);
    for _ in 0..steps {
        v.push(s);
        s = step_vec(s, &m_cs);
    }
    v
}

pub fn get_frequencies(v: Vec<usize>) -> Vec<f32> {
    let n = v.len() as f32;
    let s = {
        match v.iter().max() {
            Some(i) => *i,
            _ => 1000,
        }
    };
    let mut counts = vec![0; s + 1];
    for &item in &v {
        counts[item as usize] += 1;
    }
    counts.iter().map(|&count| count as f32 / n).collect()
}
