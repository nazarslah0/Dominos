fn main() -> Result<(), Box<dyn std::error::Error>> { domino_score::run("domino.db".into(), Box::new(|t| { println!("{t}"); Ok(()) })) }
