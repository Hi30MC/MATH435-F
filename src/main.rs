use prog_mc::{chain_sim as cs, data_parse as dp};
const MATRIX_PATH: &str = "data/mat.txt";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mat = dp::get_norm_matrix(MATRIX_PATH)?;
    // println!("{mat:.3}");
    println!("{:?}", cs::get_steady_state(&mat));

    println!("{:?}", cs::get_frequencies(cs::gen_sequence(&mat, 1000)));

    println!("{:?}", cs::gen_sequence(&mat, 1000));

    Ok(())
}
