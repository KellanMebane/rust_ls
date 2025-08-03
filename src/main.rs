use std::{fs, io};

fn main() -> io::Result<()> {
    let entries = fs::read_dir("/")?;

    for entry in entries {
        let path = entry.unwrap().path();
        println!("{}", path.to_str().unwrap());
    }

    Ok(())
}
