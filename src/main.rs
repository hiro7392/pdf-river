use std::env;
use std::error::Error;
use std::fs;

fn main() -> Result<(),Box<dyn Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("usage: cargo run -- <path to path>")?;

    let data: Vec<u8> = fs::read(&path)?;
    println!("size: {} byte",data.len());

    let header = data.get(..8).ok_or("ファイルが短すぎます")?;
    println!("ヘッダー: {}",String::from_utf8_lossy(header));

    Ok(())
}
