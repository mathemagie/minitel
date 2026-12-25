use std::env;
use std::io::{self, Read, Write};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let port_name = match args.next() {
        Some(name) => name,
        None => {
            eprintln!("Usage: cargo run --release -- <port> [baud]");
            eprintln!("Exemple macOS: cargo run --release -- /dev/cu.usbserial-XXXX");
            eprintln!("Exemple Windows: cargo run --release -- COM3");
            std::process::exit(2);
        }
    };
    let baud_rate = args
        .next()
        .map(|value| value.parse::<u32>())
        .transpose()?
        .unwrap_or(1200);

    let mut port = serialport::new(&port_name, baud_rate)
        .data_bits(serialport::DataBits::Seven)
        .parity(serialport::Parity::Even)
        .stop_bits(serialport::StopBits::One)
        .timeout(Duration::from_millis(200))
        .open()?;

    // FF efface l'écran Vidéotex et replace le curseur en début de page.
    port.write_all(b"\x0c")?;
    port.write_all(b"       MINITEL + RUST\r\n\r\n")?;
    port.write_all(b"Appuie sur les touches...\r\n")?;
    port.write_all(b"Ctrl+C dans le Terminal pour quitter.\r\n")?;
    port.flush()?;

    println!("Connecté à {port_name} à {baud_rate} bauds en 7E1.");
    println!("Appuie sur les touches du Minitel. Ctrl+C pour arrêter.");

    let mut byte = [0_u8; 1];
    loop {
        match port.read(&mut byte) {
            Ok(1) => {
                let value = byte[0];
                if (0x20..=0x7e).contains(&value) {
                    println!("0x{value:02X}  {:?}", char::from(value));
                } else {
                    println!("0x{value:02X}  (code de contrôle)");
                }
                io::stdout().flush()?;
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::TimedOut => {}
            Err(error) => return Err(error.into()),
        }
    }
}
