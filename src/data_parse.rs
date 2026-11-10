use csv::{self, Reader};
use nalgebra::DMatrix;
use std::fs::File;

pub fn get_norm_matrix(path: &str) -> Result<DMatrix<f32>, Box<dyn std::error::Error>> {
    let mut data: Reader<File> = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(path)?;
    let mat: Vec<Vec<f32>> = data
        .deserialize::<Vec<f32>>()
        // normalise to rowsum = 1
        .map(|x| -> Result<Vec<f32>, Box<dyn std::error::Error>> {
            let r = x?;
            let m: f32 = r.iter().sum::<f32>().sqrt();
            // println!("{:?}", m);
            if m == 0. {
                return Err("get_matrix: Zero Row".into());
            }
            Ok(r.iter().map(|t| t / m).collect())
        })
        .collect::<Result<Vec<Vec<f32>>, _>>()?;

    let r = mat.len();
    let c = mat[0].len();

    Ok(DMatrix::from_fn(r, c, |r, c| mat[r][c]))
}

pub fn cumsum_rows(m: &mut DMatrix<f32>) {
    m.row_iter_mut().for_each(|mut r| {
        for i in 1..r.len() {
            r[i] += r[i - 1];
        }
    });
}
