use std::path::PathBuf;

use anyhow::{bail, Context, Result};

use crate::cli::{SfoArgs, SfoCommand};
use crate::sfo::{Sfo, Value};

pub fn run(args: SfoArgs) -> Result<()> {
    match args.command {
        SfoCommand::Dump { file } => dump(&file),
        SfoCommand::New {
            file,
            title,
            title_id,
            content_id,
        } => new(&file, &title, &title_id, &content_id),
        SfoCommand::Edit {
            file,
            key,
            value,
            int,
        } => edit(&file, &key, &value, int),
    }
}

fn dump(file: &PathBuf) -> Result<()> {
    let sfo = read(file)?;
    for (key, value) in sfo.entries() {
        match value {
            Value::Str(text) => println!("{key} = {text}"),
            Value::Int(number) => println!("{key} = {number} (0x{number:08x})"),
        }
    }
    Ok(())
}

fn new(file: &PathBuf, title: &str, title_id: &str, content_id: &str) -> Result<()> {
    if file.exists() {
        bail!("{} already exists", file.display());
    }
    let mut sfo = Sfo::new();
    sfo.set_int("APP_TYPE", 1);
    sfo.set_str("APP_VER", "01.00");
    sfo.set_int("ATTRIBUTE", 0);
    sfo.set_str("CATEGORY", "gd");
    sfo.set_str("CONTENT_ID", content_id);
    sfo.set_int("DOWNLOAD_DATA_SIZE", 0);
    sfo.set_int("SYSTEM_VER", 0);
    sfo.set_str("TITLE", title);
    sfo.set_str("TITLE_ID", title_id);
    sfo.set_str("VERSION", "1.00");
    write(file, &sfo)
}

fn edit(file: &PathBuf, key: &str, value: &str, int: bool) -> Result<()> {
    let mut sfo = read(file)?;
    if int {
        let number: u32 = value
            .parse()
            .with_context(|| format!("{value:?} is not a u32"))?;
        sfo.set_int(key, number);
    } else {
        sfo.set_str(key, value);
    }
    write(file, &sfo)
}

fn read(file: &PathBuf) -> Result<Sfo> {
    let bytes = std::fs::read(file).with_context(|| format!("cannot read {}", file.display()))?;
    Sfo::parse(&bytes)
}

fn write(file: &PathBuf, sfo: &Sfo) -> Result<()> {
    std::fs::write(file, sfo.to_bytes())
        .with_context(|| format!("cannot write {}", file.display()))?;
    println!("wrote {}", file.display());
    Ok(())
}
