use prog_mc::{chain_sim as cs, data_parse as dp};
const MATRIX_PATH: &str = "data/mat.txt";

const MAP: [&str; 17] = [
    "(Dm7, 1)",
    "(G7, 1)",
    "(Gm7, 0)",
    "(C7(9), 0)",
    "(F7M, 1)",
    "(Bb7M, 1)",
    "(D7/A, 1)",
    "(Fm6/Ab, 1)",
    "(D7/A, 0)",
    "(Gm, 0)",
    "(Gm(7M), 0)",
    "(Gm6, 0)",
    "(Gm(b6), 0)",
    "(A7, 1)",
    "(G7, 0)",
    "(Am7, 0)",
    "(Dm7, 0)",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mat = dp::get_norm_matrix(MATRIX_PATH)?;
    println!("{mat:.3}");
    println!("{:?}", cs::get_steady_state(&mat));

    println!("{:?}", cs::get_frequencies(cs::gen_sequence(&mat, 1000)));

    println!(
        "{:#?}",
        cs::gen_sequence(&mat, 20)
            .iter()
            .map(|x| MAP[*x])
            .collect::<Vec<&str>>()
    );

    println!(
        "{:#?}",
        cs::gen_sequence(&mat, 20)
            .iter()
            .map(|x| MAP[*x])
            .collect::<Vec<&str>>()
    );

    Ok(())
}
