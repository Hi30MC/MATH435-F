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
            let m: f32 = r.iter().sum::<f32>();
            if m == 0. {
                return Err("get_matrix: Zero Row".into());
            }
            // println!("{:?}", m);
            Ok(r.iter().map(|t| t / m).collect())
        })
        .collect::<Result<Vec<Vec<f32>>, _>>()?;

    let r = mat.len();
    let c = mat[0].len();

    Ok(DMatrix::from_fn(r, c, |r, c| mat[r][c]))
}

pub fn cumsum_rows_mut(m: &mut DMatrix<f32>) {
    m.row_iter_mut().for_each(|mut r| {
        for i in 1..r.len() {
            r[i] += r[i - 1];
        }
    });
}

pub fn cumsum_rows(m: &DMatrix<f32>) -> DMatrix<f32> {
    let mut r = m.clone();
    for mut row in r.row_iter_mut() {
        for i in 1..row.len() {
            row[i] += row[i - 1];
        }
    }
    r
}
