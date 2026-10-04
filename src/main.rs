#[allow(unused_imports)]
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut command = String::new();
    print!("$ ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut command)?;
    print!("{}: command not found",command.trim());
    Ok(())
}
