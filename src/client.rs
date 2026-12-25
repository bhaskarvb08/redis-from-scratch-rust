use std::net::TcpStream;
use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;
    println!("Connected to {}", stream.peer_addr()?);
    
    let msg = b"Hello From Client!";
    stream.write_all(msg)?;
    stream.flush()?;

    let mut buf = [0u8; 4096];
    let bytes_read = stream.read(&mut buf)?;

    if bytes_read == 0 {
        println!("Server disconnected");
        return Ok(());
    }

    let response = String::from_utf8_lossy(&buf[..bytes_read]);
    println!("Server says: {}", response);
    
    Ok(())
}