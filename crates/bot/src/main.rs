//! Point d'entrée du bot.

fn main() {
    match sandwich_bot::tick(&[]) {
        Ok(outcome) => println!("pipeline: {outcome:?}"),
        Err(e) => {
            eprintln!("erreur: {e}");
            std::process::exit(1);
        }
    }
}
