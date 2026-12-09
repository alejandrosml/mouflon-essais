# Credits · Crédits

[English](#english) · [Français](#français)

## English

**Mouflon** © 2026 Alejandro San Martin Lamas. Free software, available under
the MIT License or the Apache License 2.0, at your option (`LICENSE-MIT`,
`LICENSE-APACHE`).

### Heritage

Mouflon is a tribute to the “screen mates” that have lived on desktops since 1995:

- **Stray Sheep**: character created by Tatsutoshi Nomura, series broadcast on
  Fuji Television (1994).
- **Stray Sheep: The Screen Mate**: the original program, published by Village
  Center, Inc. under license from Fuji Television (1995).
- **eSheep / desktopPet**: Adriano Petrucci's 64-bit remake, under the MIT
  License (<https://github.com/Adrianotiger/desktopPet>, notice below). Mouflon
  reads its pet format; the rules of its animation engine (steps, repeats,
  borders, gravity, scenes) come from its source code, rewritten in Rust.
  Pelote's behaviors are adapted from its `animations.xml` file.
- **Baaaa** (pda): a macOS port whose notes on the pitfalls of
  `CGWindowListCopyWindowInfo` guided window detection (no code taken).

- **RIFE** (Zhewei Huang et al., MIT License,
  <https://github.com/hzwer/Practical-RIFE>): the in-between images of Lainou
  and Pelote are computed with this frame interpolation network, in the ONNX
  export `walterlow/RIFE_fp32_timestep` (MIT); the network is not part of the
  app.

The rights in the characters belong to their respective owners.

### Characters in this repository

- The **Bleu du Maine** (`pets/bleu-du-maine`, the pet built into the app),
  the **Mérinos d'Arles** (`pets/merinos-d-arles`), its **Floucat**
  (`pets/floucat`, the castrated male that leads the flock, with its *redon*)
  and the **Southdown** (`pets/southdown`) are original vector drawings made
  for Mouflon after real breeds; the **Solognote** (`pets/solognote`) is an
  original watercolor painted by `tools/mouflon-peintre`. Every breed has
  three drawings, a ram, a ewe and a lamb, all original. All are under the
  same licenses as the code.
- The app icon is the head of the Floucat (`pets/floucat`), under the same
  licenses as the code.
- **Lainou** and **Pelote**, original characters by Alejandro San Martin
  Lamas, are kept only as test data (`tests/donnees/lainou`,
  `tests/donnees/pelote`) and are not shipped with the app. Their drawings are
  under the same licenses as the code; Pelote's behaviors are adapted from
  desktopPet (MIT License, `tests/donnees/pelote/NOTICE_desktopPet_MIT.txt`).
- The other twenty-four **breeds** of `pets/` (the Corsican mouflon, the
  Valais Blacknose, the Jacob and the Ouessant, then twenty more, from the
  Awassi to the Zwartbles) are original vector drawings made for Mouflon
  after the published descriptions of real breeds (breed standards, field
  studies: the sources of every breed are listed in
  [docs/sources.md](docs/sources.md)), under the same licenses as the code. For every breed, photographs were
  looked at, never copied: no third-party image is part of them.
- **Poete**, the mascot of Mouflon, is not part of this repository: it lives in
  its own repository, with its own notice.

### Sounds

The sounds of the pets of this repository are cut from recordings given to
the public domain (none requires credit; thanks to their authors all the
same):

- **Freesound** (CC0 1.0, <https://freesound.org>): the sheep and lamb
  bleats recorded by Gitanki (#172712), Sheyvan (#471162), Yuval
  (#210511), Breviceps (#644830), SergioJbs (#669872), michaelperfect
  (#710297 to #710299), pesticideX (#488573), Garuda1982 (#428103),
  EduFigueres (#266688, #266689) and craigsmith (#479651), and sheep grazing
  recorded by krnd (#319782). `tools/audio/voix.py` cuts them, and gives the
  address of each.
- **BigSoundBank** (Joseph SARDIN, CC0 1.0, <https://bigsoundbank.com>): sheep
  (#2343 to #2347), goat kids that lend their voice to Lainou the lamb (#1377
  to #1379), a small goat bell (#0010), horses grazing and chewing hay (#0990,
  #0497), jumps on grass (#1839, #1840), water stirred in a bathtub (#0192),
  and the bells of a flock of 300 sheep gathered before transhumance (#2971):
  three strokes of its biggest bell, the others softened behind it, are the
  Floucat's *redon*.
- **OpenGameArt**: a lamb bleat from the *Baby Animals Sounds Pack*
  (Technopeasant, CC0 1.0, <https://opengameart.org/content/baby-animals-sounds-pack>),
  itself cut from recordings released under CC0 on Freesound.

Every breed has two ram voices, two ewe voices and two lamb voices taken
from these recordings (the deepest for the large breeds, the highest for the small and
northern ones), the grazing recorded by krnd and the jumps on grass of
BigSoundBank; the Floucat, a wether, has only the voices of rams, and adds
its *redon*. Lainou and Pelote, kept as test data, keep their own sounds
(the goat kids, bell, horses and water of BigSoundBank, its first sheep, and
the lamb of OpenGameArt). The Corsican mouflon also has two of the original
calls below.

The three original synthetic calls (`mouflon-alarme.wav`,
`mouflon-grondement.wav`, `appel-maternel.wav`) are dedicated to the public
domain under **CC0 1.0 Universal**
(<https://creativecommons.org/publicdomain/zero/1.0/>). They are generated by
`tools/audio/synthese.py` without third-party recordings or samples. The
growl is an illustrative sound, not a validated bioacoustic reconstruction;
sources and limitations are documented in [docs/sources.md](docs/sources.md).

### Libraries

kurbo and peniko (Linebender), wgpu (gfx-rs), tiny-skia, winit, tray-icon and muda (Tauri),
usvg and resvg, objc2 and its bindings, serde, toml, roxmltree, directories and
their dependencies: permissive licenses, mostly MIT and Apache-2.0 (also Zlib,
BSD, ISC, Unicode-3.0; option-ext is under MPL-2.0, used unmodified). Their
license texts come with the app (`THIRD-PARTY-LICENSES.txt`, gathered by
`tools/mouflon-licenses`).

## Français

**Mouflon** © 2026 Alejandro San Martin Lamas. Logiciel libre, sous licence MIT
ou licence Apache 2.0, au choix (`LICENSE-MIT`, `LICENSE-APACHE`).

### Héritage

Mouflon est un hommage aux « screen mates » qui peuplent les bureaux depuis 1995 :

- **Stray Sheep** : personnage créé par Tatsutoshi Nomura, série diffusée sur
  Fuji Television (1994).
- **Stray Sheep: The Screen Mate** : le programme d'origine, édité par Village
  Center, Inc. sous licence de Fuji Television (1995).
- **eSheep / desktopPet** : remake 64 bits d'Adriano Petrucci, sous licence MIT
  (<https://github.com/Adrianotiger/desktopPet>, notice ci-dessous). Mouflon lit
  son format d'animaux ; les règles de son moteur d'animation (pas,
  répétitions, bords, gravité, scènes) viennent de son code source, réécrites
  en Rust. Les comportements de Pelote sont adaptés de son fichier
  `animations.xml`.
- **Baaaa** (pda) : portage macOS dont la description des pièges de
  `CGWindowListCopyWindowInfo` a guidé la détection des fenêtres (aucun code repris).

- **RIFE** (Zhewei Huang et al., licence MIT,
  <https://github.com/hzwer/Practical-RIFE>) : les images intermédiaires de
  Lainou et de Pelote sont calculées avec ce réseau d'interpolation, dans
  l'export ONNX `walterlow/RIFE_fp32_timestep` (MIT) ; le réseau ne fait pas
  partie de l'app.

Les droits sur les personnages appartiennent à leurs auteurs respectifs.

### Personnages de ce dépôt

- Le **Bleu du Maine** (`pets/bleu-du-maine`, l'animal intégré à l'app), le
  **Mérinos d'Arles** (`pets/merinos-d-arles`), son **Floucat**
  (`pets/floucat`, le mâle castré qui mène le troupeau, avec son redon) et le
  **Southdown** (`pets/southdown`) sont des dessins vectoriels originaux
  faits pour Mouflon d'après de vraies races ; la **Solognote**
  (`pets/solognote`) est une aquarelle originale peinte par
  `tools/mouflon-peintre`. Chaque race a trois dessins, un bélier, une brebis
  et un agneau, tous originaux. Tous sont sous les mêmes licences que le
  code.
- L'icône de l'app est la tête du Floucat (`pets/floucat`), sous les mêmes
  licences que le code.
- **Lainou** et **Pelote**, personnages originaux d'Alejandro San Martin
  Lamas, ne restent que comme données de test (`tests/donnees/lainou`,
  `tests/donnees/pelote`) et ne sont pas livrés avec l'app. Leurs dessins
  sont sous les mêmes licences que le code ; les comportements de Pelote sont
  adaptés de desktopPet (licence MIT,
  `tests/donnees/pelote/NOTICE_desktopPet_MIT.txt`).
- Les vingt-quatre autres **races** de `pets/` (le mouflon de Corse, le Nez
  noir, le Jacob et l'Ouessant, puis vingt autres, de l'Awassi au Zwartbles)
  sont des dessins vectoriels originaux faits pour Mouflon d'après les
  descriptions publiées de races réelles (standards des races, études de
  terrain : les sources de chaque race sont dans
  [docs/sources.md](docs/sources.md)), sous les mêmes licences que le code. Pour toutes les races, les
  photographies ont été regardées, jamais copiées : aucune image de tiers
  n'en fait partie.
- **Poete**, la mascotte de Mouflon, ne fait pas partie de ce dépôt : il vit
  dans son propre dépôt, avec sa propre notice.

### Sons

Les sons des animaux de ce dépôt sont découpés dans des enregistrements
versés au domaine public (aucun n'exige de mention ; merci quand même à
leurs auteurs) :

- **Freesound** (CC0 1.0, <https://freesound.org>) : les bêlements de
  moutons et d'agneaux enregistrés par Gitanki (n° 172712),
  Sheyvan (n° 471162), Yuval (n° 210511), Breviceps (n° 644830), SergioJbs
  (n° 669872), michaelperfect (n° 710297 à 710299), pesticideX (n° 488573),
  Garuda1982 (n° 428103), EduFigueres (n° 266688, 266689) et craigsmith
  (n° 479651), et le broutage enregistré par krnd (n° 319782).
  `tools/audio/voix.py` les découpe, et donne l'adresse de chacun.
- **BigSoundBank** (Joseph SARDIN, CC0 1.0, <https://bigsoundbank.com>) : des
  moutons (n° 2343 à 2347), des chevreaux qui prêtent leur voix à Lainou
  l'agneau (n° 1377 à 1379), une petite cloche de chèvre (n° 0010), des chevaux
  qui broutent et mâchent du foin (n° 0990, 0497), des sauts dans l'herbe
  (n° 1839, 1840), de l'eau remuée dans une baignoire (n° 0192), et les
  cloches d'un troupeau de 300 moutons réuni avant la transhumance
  (n° 2971) : trois coups de sa plus grosse cloche, les autres atténuées
  derrière, font le redon du Floucat.
- **OpenGameArt** : un bêlement d'agneau du *Baby Animals Sounds Pack*
  (Technopeasant, CC0 1.0, <https://opengameart.org/content/baby-animals-sounds-pack>),
  lui-même découpé dans des enregistrements publiés sous CC0 sur Freesound.

Chaque race a deux voix de bélier, deux de brebis et deux d'agneau, prises
dans ces enregistrements (les plus graves aux grandes races, les plus aiguës
aux petites et à celles du Nord), le broutage enregistré par krnd et les
sauts dans l'herbe de BigSoundBank ; le Floucat, castré, n'a que des voix de
bélier, et y ajoute son redon. Lainou et Pelote, gardés comme données de
test, gardent leurs propres sons (les chevreaux, la cloche, les chevaux et
l'eau de BigSoundBank, ses premiers moutons, et l'agneau d'OpenGameArt). Le
mouflon de Corse a en plus deux des appels synthétiques ci-dessous.

Les trois appels synthétiques originaux de Mouflon sont dédiés au domaine
public sous **CC0 1.0 Universal**
(<https://creativecommons.org/publicdomain/zero/1.0/>) :

- `pets/mouflon-corse/sons/mouflon-alarme.wav` : évocation du chuintement
  d'alarme du mouflon ;
- `pets/mouflon-corse/sons/mouflon-grondement.wav` : évocation sonore de
  parade, sans prétendre restituer un cri de rut mesuré ; les sources
  divergent sur l'existence d'un appel propre au rut ;
- `crates/mouflon-app/assets/appel-maternel.wav` : évocation du bêlement
  grave à bouche fermée d'une brebis à son agneau.

`tools/audio/synthese.py` les régénère sans enregistrement ni échantillon
tiers. Les sources de comportement et les limites de ces choix sont dans
[docs/sources.md](docs/sources.md). Les fréquences et
durées des WAV sont des choix sonores, pas des mesures sur des animaux.

### Bibliothèques

kurbo et peniko (Linebender), wgpu (gfx-rs), tiny-skia, winit, tray-icon et muda (Tauri),
usvg et resvg, objc2 et ses bindings, serde, toml, roxmltree, directories et
leurs dépendances : licences permissives, surtout MIT et Apache-2.0 (aussi
Zlib, BSD, ISC, Unicode-3.0 ; option-ext est sous MPL-2.0, utilisée telle quelle).
Leurs textes de licence accompagnent l'app (`THIRD-PARTY-LICENSES.txt`, réunis
par `tools/mouflon-licenses`).

## desktopPet — MIT License

```text
MIT License

Copyright (c) [2016] [Adriano Petrucci]

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
