/*

The "Arrange, Act, Assert" Pattern

Almost every good unit test follows three simple steps:
• Arrange: Set up the inputs, dummy data, or initial state.
• Act: Call the single function or method you are testing.
• Assert: Verify that the output or resulting state matches what you expected.


*/

/*
    now to optimize

*/

use tokio::time::{timeout, Duration};
use tokio::net::UdpSocket;
use std::io::ErrorKind;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // create a socket with tokio and send a packet over to python server
    // Python server sends back the port and utilize that port

    let sock: UdpSocket = UdpSocket::bind("0.0.0.0:0").await?;
    let mut buf = [0; 1024];


    let (peer_len, peer_addr) = loop {
        sock.send_to(b"hi", "127.0.0.1:80").await?;


        
        match timeout(Duration::from_secs(1), sock.recv_from(&mut buf)).await {
            Ok(Ok((len, addr))) if len > 0 => {
                break (len, addr);
            }
            Ok(res) => res,

            Ok(Ok(_)) => continue,

            Ok(Err(e)) if e.kind() == ErrorKind::ConnectionReset => {
                println!("Rendevous server is not running...");
                tokio::time::sleep(Duration::from_millis(200)).await;

                continue;
            }

            Ok(Err(e)) => return Err(e.into()),

            Err(_) => {
                println!("Timed out waiting for reply, retrying...");
                continue;
            }

        };



    };


    let packet = &buf[..peer_len];

    if let Ok(msg) = std::str::from_utf8(packet) { // packet is sending message
        if let Ok(port) = msg.trim().parse::<u16>() {
            println!("{port}");

            // now after receiving the port now use it to create a boringtun

        } else {
            eprintln!("Failed to parse port from message: {msg}");
        }

    }
    

    Ok(())
}
