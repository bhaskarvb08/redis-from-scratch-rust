
use socket2::{Domain, Protocol, Socket, Type};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};

fn main() -> io::Result<()> {
    // Create TCP socket (IPv4)
    let socket = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))?;

    // SO_REUSEADDR
    socket.set_reuse_address(true)?;

    // Bind
    let addr: SocketAddr = "0.0.0.0:8080"
        .parse()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

    socket.bind(&addr.into())?;

    // Listen
    socket.listen(libc::SOMAXCONN as i32)?;

    // Convert Socket into TcpListener
    let listener: TcpListener = socket.into();

    println!("Server listening on {}", listener.local_addr()?);

    loop {
        match listener.accept() {
            Ok((mut stream, addr)) => {
                println!("New client connected: {}", addr);

                if let Err(e) = do_something(&mut stream) {
                    eprintln!("Client {} error: {}", addr, e);
                }
            }
            Err(e) => {
                eprintln!("accept() error: {}", e);
                continue;
            }
        }
    }
}

fn do_something(stream: &mut TcpStream) -> io::Result<()> {
    let peer = stream.peer_addr()?;

    let mut buffer = [0u8; 4096];

    let bytes_read = match stream.read(&mut buffer) {
        Ok(0) => {
            println!("Client disconnected: {}", peer);
            return Ok(());
        }
        Ok(n) => n,
        Err(e) => {
            eprintln!("read() error from {}: {}", peer, e);
            return Err(e);
        }
    };

    let received = String::from_utf8_lossy(&buffer[..bytes_read]);
    println!("[{}] Received: {}", peer, received.trim_end());

    match stream.write(b"Hello From Server") {
        Ok(n) => {
            println!("[{}] Sent {} bytes", peer, n);
        }
        Err(e) => {
            eprintln!("write() error to {}: {}", peer, e);
            return Err(e);
        }
    }

    Ok(())
}
