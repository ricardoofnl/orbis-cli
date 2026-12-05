use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use anyhow::{bail, Context, Result};

use crate::cli::SendArgs;

pub fn run(args: SendArgs) -> Result<()> {
    let bytes = std::fs::read(&args.file)
        .with_context(|| format!("cannot read {}", args.file.display()))?;
    if bytes.is_empty() {
        bail!("{} is empty", args.file.display());
    }

    let address = format!("{}:{}", args.ip, args.port);
    let socket = address
        .to_socket_addrs()
        .with_context(|| format!("cannot resolve {address}"))?
        .next()
        .with_context(|| format!("{address} did not resolve to an address"))?;

    let mut stream = TcpStream::connect_timeout(&socket, Duration::from_secs(10))
        .with_context(|| format!("cannot connect to {address}"))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(120)))
        .context("cannot set a write timeout")?;
    stream
        .write_all(&bytes)
        .with_context(|| format!("cannot send to {address}"))?;
    stream.flush().context("cannot flush the connection")?;

    println!("sent {} bytes to {address}", bytes.len());
    Ok(())
}
