use csv::{self, Reader};
use nalgebra::{self as na, DMatrix};
use std::fs::File;

pub fn get_matrix(path: &str) -> Result<DMatrix<f32>, Box<dyn std::error::Error>> {
    let mut data: Reader<File> = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(path)?;
    let mat: Vec<Vec<f32>> = data
        .deserialize()
        .collect::<Result<Vec<Vec<f32>>, csv::Error>>()?;

    let r = mat.len();
    let c = mat[0].len();

    Ok(DMatrix::from_fn(r, c, |r, c| mat[r][c]))
}
