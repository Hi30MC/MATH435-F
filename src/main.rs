use prog_mc::data_parse;

const MATRIX_PATH: &str = "data/mat.txt";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mat = data_parse::get_matrix(MATRIX_PATH)?;

    println!("{mat:.3}");

    Ok(())
}
