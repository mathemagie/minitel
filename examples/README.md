# Exemples Python et Rust

Les deux programmes affichent une page de test puis lisent les octets transmis par le clavier sur la liaison série. Ils partent du réglage documenté pour le Minitel 1 Bistandard en mode local : **1 200 bauds, 7 bits, parité paire, 1 bit d’arrêt (7E1)**. Le Minitel démarre en mode Vidéotex 40 colonnes. Si son débit a été changé, le remettre à 1 200 bauds avec `Fnct` et `P` pressées ensemble, puis `1`. Si le Minitel est réglé à un autre débit, passer le même débit au programme.

En mode local, le Minitel envoie les caractères tapés au port périphérique et les affiche aussi localement. Les touches de fonction seules peuvent ne rien envoyer en mode Vidéotex. Les exemples affichent chaque octet reçu en hexadécimal, ce qui aide à identifier les caractères, contrôles et séquences réellement transmis. L’interprétation des touches de fonction dépend du standard et de la configuration du clavier. La réception avec le câble et l’appareil réels reste à valider.

La liaison est bidirectionnelle en mode local. Elle utilise des signaux TTL à collecteur ouvert. Il faut donc employer un câble USB-série câblé pour Minitel, comme celui indiqué dans le README, et non un adaptateur RS-232 nu. La broche 1 de la DIN est l’entrée de données du Minitel, la broche 2 la masse, la broche 3 sa sortie de données, la broche 4 le signal « périphérique prêt à transmettre » et la broche 5 une sortie d’alimentation qui dépend de la version. Les exemples n’utilisent pas la broche d’alimentation.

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
