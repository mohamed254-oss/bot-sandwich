//! `gen-cases` : génère les 200 cas de l'oracle par simulation revm.
//!
//! Usage : gen-cases <SandwichLab.bin> <UniswapV2Factory.bin> <ERC20.bin> <dossier> [seed]

use std::path::Path;
use std::process::ExitCode;

use oracle::cases::{generate, DEFAULT_SEED};
use oracle::sim::Lab;

fn run(args: &[String]) -> Result<(), String> {
    let [lab, factory, erc20, out, rest @ ..] = args else {
        return Err(
            "usage : gen-cases <lab.bin> <factory.bin> <erc20.bin> <dossier> [seed]".into(),
        );
    };
    let seed = match rest.first() {
        Some(s) => s.parse::<u64>().map_err(|e| format!("seed : {e}"))?,
        None => DEFAULT_SEED,
    };
    let read = |p: &String| std::fs::read_to_string(p).map_err(|e| format!("{p} : {e}"));
    let mut lab =
        Lab::deploy(&read(lab)?, &read(factory)?, &read(erc20)?).map_err(|e| e.to_string())?;
    let (cases, rejected) = generate(&mut lab, seed).map_err(|e| e.to_string())?;

    let dir = Path::new(out);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for c in &cases {
        let path = dir.join(format!("cas-{:03}.json", c.id));
        let json = serde_json::to_string_pretty(c).map_err(|e| e.to_string())?;
        std::fs::write(&path, json + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!(
        "{} cas écrits dans {} (seed {seed}, {rejected} tirages rejetés)",
        cases.len(),
        dir.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erreur : {e}");
            ExitCode::FAILURE
        }
    }
}
