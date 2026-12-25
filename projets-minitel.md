# Projets existants autour du Minitel

Recherche effectuée le 25 décembre 2026. Cette sélection référence des projets, outils et services repérés en ligne. Un lien public ne garantit pas que le projet soit encore maintenu ou compatible avec chaque modèle.

## Services et portails

- [MiniPavi](https://www.minipavi.fr/index.html) est un point d’accès Vidéotex moderne, avec [code source public](https://github.com/ludosevilla/minipavi). Bonne référence pour créer un menu de services ou héberger un serveur Minitel.
- [3615 OLIPIX](https://olipix.fr/) est un exemple de service contemporain. Un [article sur les services actuels](https://www.rom-game.fr/news/6236-Minitel%2BOlipix.html) cite météo, horaires de train, programmes TV, chat et choix musical.
- [EMinEx](https://github.com/ludosevilla/EMinEx) émule un terminal Vidéotex sur MSX1 et peut accéder à MiniPavi via un modem Wi-Fi adapté.

## Bibliothèques et passerelles

- [pynitel](https://github.com/cquest/pynitel) est une bibliothèque Python expérimentale pour écrire des logiciels et services Minitel. Le dépôt évoque un annuaire web et une interface 3615 ULLA transformée en client Mastodon.
- [Minitel1B_Hard](https://github.com/eserandour/Minitel1B_Hard) et [Minitel1B_Soft](https://github.com/eserandour/Minitel1B_Soft) sont des bibliothèques Arduino pour UART matériel ou broches logicielles. Voir la [liste des fonctions](https://entropie.org/3615/index.php/software/) pour texte, mosaïque, curseur et modes.
- [Socketel](https://github.com/iodeo/Socketel) est un portail MicroPython pour un microcontrôleur Wi-Fi qui relie le Minitel aux services réseau.
- [Minitel-HA](https://github.com/Mrt0t0/Minitel-HA) propose une interface Vidéotex pour Home Assistant, depuis un vrai Minitel ou un émulateur navigateur.
- [3615-Home-Assistant](https://github.com/MemoireMorte/3615-Home-Assistant) utilise un ESP32 pour afficher des informations domotiques.
- [M-Kiwi](https://github.com/beddy70/M-Kiwi) est un serveur moderne autour de VTML, format de description de pages. Son README documente un client série 7E1.
- [Lefninois/Minitel](https://github.com/Lefninois/Minitel) fournit une bibliothèque Arduino pour créer des écrans et motifs semi-graphiques.

## Matériel et autonomie

- [rebootMinitel](https://github.com/eserandour/rebootMinitel) transforme le Minitel en petit ordinateur avec Arduino, carte SD, horloge et interpréteur BASIC. Sa [présentation](https://entropie.org/3615/index.php/2023/08/18/rebootminitel/) décrit sauvegarde de programmes, scores, relevés et usage de capteurs.
- [MiniMit](https://github.com/multiplie-fr/minimit) est un projet ESP32 destiné à apporter le réseau au Minitel. Voir sa [présentation](https://entropie.org/3615/index.php/2023/03/06/minimit/).
- Cet [article du FabLab de Chalon](https://fablab-chalon.fr/wp-content/uploads/2024/06/Article-Minitel-Description-detaillee.pdf) présente une liaison ESP32 UART et du code d’affichage.
- [Un Minitel comme terminal Linux USB](https://pila.fr/wordpress/archives/361) décrit une interface USB-série pour employer le Minitel comme console. Vérifier le câblage selon l’interface et le modèle.

## Édition, émulation et images

- [MiEdit](https://github.com/Zigazou/miedit) propose un éditeur et un émulateur Minitel dans le navigateur. Sa [documentation](https://github.com/Zigazou/miedit/blob/master/EMULATOR.md) explique l’intégration du clavier virtuel.
- [jfdelnero/minitel](https://github.com/jfdelnero/minitel) rassemble des outils Vidéotex, dont [VDT2BMP](https://github.com/jfdelnero/minitel/tree/master/VDT2BMP) et [Minitel_VDT2WAV](https://github.com/jfdelnero/minitel/tree/master/Minitel_VDT2WAV), qui produit du signal audio V.23 depuis des pages.
- [3615 TuVeuxMaPhoto?](https://info.blaisepascal.fr/3615-tuveuxmaphoto/) convertit une image envoyée par HTTP en caractères semi-graphiques. Une bonne piste pour un service photo en mosaïque Vidéotex.

## Idées qu’on peut en tirer

- Un menu de services proposant météo, trains, musique et jeux.
- Un tableau de bord Home Assistant avec température et états de la maison.
- Une boîte de réception Mastodon ou un mur de messages en Vidéotex.
- Un éditeur web pour composer des pages 40 colonnes et les envoyer par USB série.
- Un convertisseur d’images en mosaïque avec aperçu navigateur.
- Un serveur Raspberry Pi qui reçoit les touches, interroge des API et renvoie des pages.
- Un petit ordinateur Minitel qui sauvegarde jeux, scores et relevés sur carte SD.

Pour le branchement USB au Mac, les références les plus proches sont [pynitel](https://github.com/cquest/pynitel), [MiEdit](https://github.com/Zigazou/miedit), le [terminal Linux USB](https://pila.fr/wordpress/archives/361) et les [spécifications STUM1B](https://jbellue.github.io/stum1b/). Pour le Wi-Fi embarqué, regarder [Socketel](https://github.com/iodeo/Socketel), [MiniMit](https://github.com/multiplie-fr/minimit) et [Minitel-HA](https://github.com/Mrt0t0/Minitel-HA).
