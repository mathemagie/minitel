# Exemples Python et Rust

Les deux programmes affichent une page de test puis lisent les octets transmis par le clavier sur la liaison série. Ils partent du réglage documenté pour le Minitel 1 Bistandard en mode local : **1 200 bauds, 7 bits, parité paire, 1 bit d’arrêt (7E1)**. Si le Minitel est réglé à un autre débit, passer le même débit au programme.

Les touches de fonction peuvent envoyer plusieurs octets ou des codes de contrôle. Les exemples affichent les octets reçus en hexadécimal afin de permettre leur identification. Leur interprétation dépend du mode du Minitel. La réception avec le câble et l’appareil réels reste à valider.

## Python

Installer Python 3 et pyserial, puis lancer l’exemple avec le port série. Sur macOS, le port ressemble souvent à `/dev/cu.usbserial-XXXX`.

```sh
python3 -m venv .venv
source .venv/bin/activate
python -m pip install pyserial
python examples/minitel.py /dev/cu.usbserial-XXXX
```

Sur Windows, remplacer le port par exemple par `COM3`.

## Rust

Installer Rust avec rustup, puis lancer le projet Cargo.

```sh
cd examples/minitel-rust
cargo run --release -- /dev/cu.usbserial-XXXX
```

Le débit peut être donné en second argument, par exemple `cargo run --release -- /dev/cu.usbserial-XXXX 4800`. Sur Windows, remplacer le port par exemple par `COM3`.
