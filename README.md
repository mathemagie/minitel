# Minitel — Piloter un terminal Télic Alcatel depuis un Mac en USB-C

Le Mac peut envoyer des pages personnalisées au Minitel et recevoir les touches de son clavier. Le montage utilise la prise arrière, sans démontage, sans soudure et sans ligne téléphonique.

## Appareil identifié sur les photos

- **Façade** — marquage `MINITEL 1` et logo Télic Alcatel.
- **Modèle probable** — Minitel 1 Bistandard (M1B), de la seconde moitié des années 1980. Les touches `Fnct`, `Ctrl`, `Esc` et les quatre flèches correspondent au [clavier de la notice Télic](https://www.minitel-alcatel.fr/documents/M1B_1986/Mode%20d%27emploi%20M1B.pdf#page=4). La référence exacte et l’année de fabrication restent à confirmer.
- **Prise confirmée** — la photo derrière le cache coulissant montre une **prise péri-informatique DIN femelle à 5 broches**. Elle se trouve à droite de la grande grille d’aération quand on regarde l’arrière du Minitel.
- **À tester** — l’écran, le clavier et la transmission des données dans les deux sens entre le Mac et le Minitel.

## Premier test sans câble USB

1. Laisser le cordon téléphonique débranché. Brancher uniquement le Minitel sur le secteur et l’allumer.
2. Attendre l’apparition d’un **F en haut à droite** de l’écran. Le Minitel est alors en mode local.
3. Taper `BONJOUR` sur le clavier du Minitel, sans appuyer sur `Connexion/Fin`.

Si le mot apparaît, l’écran et les touches utilisées fonctionnent en local. Il faudra encore tester la prise DIN avec le Mac.

## Matériel et budget indicatif

| Matériel | Prix indicatif |
|---|---:|
| [Câble série spécial Minitel, USB-A mâle vers DIN 5 broches mâle](https://www.ebay.fr/itm/315958961464), variante **FT232RL** conseillée | 18 € |
| Adaptateur USB-C mâle vers USB-A femelle pour les données, si nécessaire | 5 à 10 € |
| **Total avec adaptateur, hors livraison** | **23 à 28 €** |

Si le Mac ou son hub possède déjà une prise USB-A libre, le câble seul suffit. Choisir un câble explicitement prévu pour le Minitel. La référence FT232RL désigne la puce de conversion et ne garantit pas à elle seule le bon câblage. Le M1B utilise des signaux série TTL à collecteur ouvert. Un câble USB-MIDI ou un adaptateur USB-RS232 seul ne convient pas.

## Branchement

```text
Mac (USB-C)
    │
Adaptateur USB-C vers USB-A
    │
Câble USB-A vers DIN pour Minitel (FT232RL)
    │
Prise DIN 5 broches derrière le cache du Minitel
```

Éteindre et débrancher le Minitel avant de raccorder la fiche DIN. Faire coulisser le cache, aligner la fiche avec l’encoche de la prise et l’enfoncer sans forcer. Laisser l’extrémité USB débranchée jusqu’au repérage du port série à l’étape 2.

Le Minitel conserve sa propre alimentation secteur. Le câble USB transporte les données. Le Mac envoie du texte et des commandes d’affichage au Minitel, qui compose lui-même l’image. Cette liaison ne permet pas de recopier le bureau macOS comme sur un écran HDMI.

## Essai avec le Mac

Pour commencer, conserver les réglages d’origine du **M1B en mode local Vidéotex**. La prise série fonctionne à **1 200 bauds** au format **7E1** (7 bits de données, parité paire et 1 bit d’arrêt). Le M1B accepte aussi 300 et 4 800 bauds. Les deux appareils doivent toujours utiliser le même débit.

### 1. Préparer Python sur le Mac

Avec Python 3 installé, ouvrir le Terminal et exécuter les commandes suivantes.

```sh
cd ~/mesprojets/perso/Minitel
python3 -m venv .venv
source .venv/bin/activate
python -m pip install pyserial
```

### 2. Repérer le port série

Exécuter cette commande avant puis après avoir branché le câble USB au Mac.

```sh
ls /dev/cu.*
```

Le nouveau nom, par exemple `/dev/cu.usbserial-XXXX`, correspond au câble. Rebrancher le Minitel sur le secteur, l’allumer et attendre le `F` en haut à droite.

### 3. Tester l’affichage et le clavier

Dans le même Terminal, coller le bloc suivant après avoir remplacé `/dev/cu.usbserial-XXXX` par le nom relevé à l’étape précédente. Quand le Mac le demande, appuyer sur la touche **A du Minitel** dans les 15 secondes.

```sh
python - <<'PY'
import serial

with serial.Serial(
    "/dev/cu.usbserial-XXXX",
    baudrate=1200,
    bytesize=7,
    parity="E",
    stopbits=1,
    timeout=15,
) as minitel:
    minitel.write(b"\x0c")  # Efface la page et ramène le curseur en haut
    minitel.write(b"       3615 MINITEL\r\n\r\n")
    minitel.write(b"   BONJOUR AURELIEN !\r\n")
    minitel.flush()
    print("Appuie sur A sur le clavier du Minitel (15 secondes).")
    touche = minitel.read(1)
    if touche in (b"A", b"a"):
        print("Le Mac a reçu la lettre A.")
    elif touche:
        print("Autre octet reçu sur le Mac :", repr(touche))
    else:
        print("Aucune donnée reçue en 15 secondes.")
PY
```

- **Mac → Minitel** — l’écran doit afficher `3615 MINITEL`, puis `BONJOUR AURELIEN !` deux lignes plus bas.
- **Minitel → Mac** — le Terminal doit afficher `Le Mac a reçu la lettre A.` Voir le A sur l’écran du Minitel seul ne suffit pas à vérifier le retour vers le Mac.

Si le texte est illisible, rétablir les 1 200 bauds sur le M1B en appuyant simultanément sur `Fnct` et `P`, puis en les relâchant avant de taper `1`. Relancer ensuite le test. Pour les premiers essais, utiliser du texte sans accents. Les caractères accentués demandent un encodage adapté au Vidéotex.

## Idées de projets

En mode Vidéotex, une page offre 40 colonnes et 24 lignes utiles, plus une ligne de service. Les caractères en mosaïque permettent de dessiner des formes et de reproduire des images simplifiées. Le M1B propose aussi un affichage de texte sur 80 colonnes en mode mixte ou téléinformatique.

- **3615 GPT** — discuter avec une IA depuis le clavier du Minitel.
- **3615 METEO** et **3615 NEWS** — consulter les prévisions et les actualités.
- **3615 SPOTIFY** — afficher le titre en cours et piloter la lecture.
- **3615 PIXEL** — transformer des photos en mosaïques.
- **3615 DOMOTIQUE** et **3615 JEUX** — commander des objets connectés ou jouer au clavier.

Une page web locale dans Chrome pourrait servir à composer et envoyer les écrans depuis le Mac. Pour une installation autonome, un Raspberry Pi Zero 2 W connecté en Wi-Fi pourrait ensuite prendre le relais du Mac.

## Documentation

- [Mode d’emploi du Minitel 1B, page 10 — prise péri-informatique](https://www.minitel-alcatel.fr/documents/M1B_1986/Mode%20d%27emploi%20M1B.pdf#page=10)
- [Spécifications électriques et série du Minitel 1B, pages 71 et 72](https://www.goto10.fr/minitel/specifications/stum1b.pdf#page=71)
- [Spécifications du Minitel 1B en ligne — affichage et commandes Vidéotex](https://jbellue.github.io/stum1b/)
