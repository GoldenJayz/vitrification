/*

The "Arrange, Act, Assert" Pattern

Almost every good unit test follows three simple steps:
• Arrange: Set up the inputs, dummy data, or initial state.
• Act: Call the single function or method you are testing.
• Assert: Verify that the output or resulting state matches what you expected.


*/

/*


*/

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener

#[tokio::main]
fn main() {
    let lib = libloading::Library::new("../deps/wireguard.h");
    println!("Hello, world!");
}
