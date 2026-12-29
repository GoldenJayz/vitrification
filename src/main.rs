use tokio::net::UdpSocket;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // create a socket with tokio and send a packet over to python server
    // Python server sends back the port and utilize that port
    println!("Hello, world!");

    let sock = UdpSocket::bind("0.0.0.0:0").await?;
    let sent = sock.send_to(b"hi", "127.0.0.1:80").await?;

    println!("send {sent} bytes");

    Ok(())
}
