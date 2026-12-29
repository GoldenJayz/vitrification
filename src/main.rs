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
    let mut buf = [0; 1024];
    let (len, addr) = sock.recv_from(&mut buf).await?;

    let packet = &buf[..len];

    if let Ok(msg) = std::str::from_utf8(packet) { // packet is sending message
        println!("Message from {addr}: {msg}");
        if let Ok(port) = msg.trim().parse::<u16>() {
            println!("{port}");

            // now after receiving the port now use it to create a boringtun

        } else {
            eprintln!("Failed to parse port from message: {msg}");
        }

    }
    println!("{:?} bytes received from {:?}", packet, addr);
    

    Ok(())
}
