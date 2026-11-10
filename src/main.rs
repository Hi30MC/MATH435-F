use nalgebra::dvector;
use prog_mc::{chain_sim as cs, data_parse as dp};
const MATRIX_PATH: &str = "data/mat.txt";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut mat = dp::get_norm_matrix(MATRIX_PATH)?;
    println!("{:?}", cs::get_steady_state(&mat));

    // dp::cumsum_rows(&mut mat);
    // let mut v = dvector![0, 1, 0];
    // cs::step_vec(&mut v, &mat);

    println!("{mat:.3}");

    Ok(())
}
