/*

The "Arrange, Act, Assert" Pattern

Almost every good unit test follows three simple steps:
• Arrange: Set up the inputs, dummy data, or initial state.
• Act: Call the single function or method you are testing.
• Assert: Verify that the output or resulting state matches what you expected.


*/

/*


*/


use tokio::net::UdpSocket;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // create a socket with tokio and send a packet over to python server
    // Python server sends back the port and utilize that port
    println!("Hello, world!");

    let sock = UdpSocket::bind("0.0.0.0:0").await?;
    let sent = sock.send_to(b"hi", "127.0.0.1:80").await?;

    println!("send {sent} bytes");

    // now have it listen now

    let (len, addr) = sock.recvfrom(&mut buf).await?;
    println!("{:?} bytes received from {:?}", len, addr);
    
    // sock.send_to(b"i kidnap autistic kids");

    Ok(())
}
