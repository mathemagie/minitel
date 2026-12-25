#!/usr/bin/env python3
"""Affiche une page de test puis affiche les octets reçus du clavier Minitel."""

import argparse
import sys

import serial


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Écrit un message sur le Minitel et lit les touches série."
    )
    parser.add_argument(
        "port",
        help="port série, par exemple /dev/cu.usbserial-XXXX ou COM3",
    )
    parser.add_argument("--baud", type=int, default=1200, help="débit (défaut : 1200)")
    args = parser.parse_args()

    try:
        with serial.Serial(
            args.port,
            baudrate=args.baud,
            bytesize=serial.SEVENBITS,
            parity=serial.PARITY_EVEN,
            stopbits=serial.STOPBITS_ONE,
            timeout=0.2,
        ) as minitel:
            # FF efface l'écran Vidéotex et replace le curseur en début de page.
            minitel.write(b"\x0c")
            minitel.write(b"       MINITEL + PYTHON\r\n\r\n")
            minitel.write(b"Appuie sur les touches...\r\n")
            minitel.write(b"Ctrl+C dans le Terminal pour quitter.\r\n")
            minitel.flush()

            print(f"Connecté à {args.port} à {args.baud} bauds en 7E1.")
            print("Appuie sur les touches du Minitel. Ctrl+C pour arrêter.")
            while True:
                data = minitel.read(1)
                if data:
                    value = data[0]
                    printable = chr(value) if 0x20 <= value <= 0x7E else ""
                    if printable:
                        print(f"0x{value:02X}  {printable!r}")
                    else:
                        print(f"0x{value:02X}  (code de contrôle)")
    except serial.SerialException as exc:
        print(f"Erreur sur le port série : {exc}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print("\nArrêt.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
