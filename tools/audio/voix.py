#!/usr/bin/env python3
"""Les voix du troupeau : les bêlements des béliers, des brebis et des agneaux,
et le broutage, coupés dans des enregistrements versés au domaine public
(CC0 1.0).

Les enregistrements ne sont pas dans le dépôt. On les télécharge (adresses
dans `SOURCES`) dans un dossier, chacun sous le nom de sa clé suivi de son
extension d'origine (`freesound-210511.wav`, `bigsoundbank-2344.flac`…) :

    python3 tools/audio/voix.py dossier-des-enregistrements [dossier]

Sans dossier, chaque race reçoit ses prises dans `pets/<race>/sons/` (ses
anciens bêlements et son ancien broutage retirés), et les lignes `bele` et
`broute` de son `pet.toml` sont réécrites, volume et bouche gardés. Avec un
dossier, toutes les prises y sont écrites, et rien d'autre n'est touché.

Chaque prise est un bêlement entier, tel qu'il a été enregistré : ni étiré,
ni rehaussé, ni débruité. On enlève seulement ce qui est sous la voix (un
passe-haut), on fond l'entrée et la sortie, on règle le niveau, puis le MP3.
Il faut numpy, scipy et ffmpeg ; le script rend les mêmes fichiers à chaque
fois (avec les mêmes versions de ffmpeg et de LAME). Deux fichiers pour une
même clé (un aperçu resté à côté de l'original) : il s'arrête.
"""

import re
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np
from scipy.signal import butter, sosfiltfilt

SR = 44100
RACINE = Path(__file__).resolve().parents[2]

# Les enregistrements : clé → (banque, auteur, titre, adresse). Tous en CC0 1.0.
SOURCES = {
    "freesound-172712": ("Freesound", "Gitanki", "sheep.wav",
                         "https://freesound.org/people/Gitanki/sounds/172712/"),
    "freesound-471162": ("Freesound", "Sheyvan", "Sheep Bleating",
                         "https://freesound.org/people/Sheyvan/sounds/471162/"),
    "bigsoundbank-2344": ("BigSoundBank", "Joseph SARDIN", "Sheep #2",
                          "https://bigsoundbank.com/sheep-2-s2344.html"),
    "bigsoundbank-2346": ("BigSoundBank", "Joseph SARDIN", "Sheep #4",
                          "https://bigsoundbank.com/sheep-4-s2346.html"),
    "bigsoundbank-2347": ("BigSoundBank", "Joseph SARDIN", "Sheep #5",
                          "https://bigsoundbank.com/sheep-5-s2347.html"),
    "freesound-210511": ("Freesound", "Yuval", "sheep bleat outdoors",
                         "https://freesound.org/people/Yuval/sounds/210511/"),
    "freesound-644830": ("Freesound", "Breviceps", "Loud Sheep Bah",
                         "https://freesound.org/people/Breviceps/sounds/644830/"),
    "freesound-669872": ("Freesound", "SergioJbs", "bah bala oveja/baa bleat sheep.WAV",
                         "https://freesound.org/people/SergioJbs/sounds/669872/"),
    "freesound-710297": ("Freesound", "michaelperfect", "Sheep baaing 2 - Norwegian sheep",
                         "https://freesound.org/people/michaelperfect/sounds/710297/"),
    "freesound-710298": ("Freesound", "michaelperfect", "Sheep baaing 3 - Norwegian sheep",
                         "https://freesound.org/people/michaelperfect/sounds/710298/"),
    "freesound-710299": ("Freesound", "michaelperfect", "Sheep baaing 4 - Norwegian sheep",
                         "https://freesound.org/people/michaelperfect/sounds/710299/"),
    "freesound-488573": ("Freesound", "pesticideX", "lamb bleet005.wav",
                         "https://freesound.org/people/pesticideX/sounds/488573/"),
    "freesound-428103": ("Freesound", "Garuda1982", "sheep bleat sound",
                         "https://freesound.org/people/Garuda1982/sounds/428103/"),
    "freesound-266688": ("Freesound", "EduFigueres", "baby lamb calling his mother2.WAV",
                         "https://freesound.org/people/EduFigueres/sounds/266688/"),
    "freesound-266689": ("Freesound", "EduFigueres", "baby lamb calling his mother .WAV",
                         "https://freesound.org/people/EduFigueres/sounds/266689/"),
    "freesound-479651": ("Freesound", "craigsmith", "R01-31-Lamb Bleating.wav",
                         "https://freesound.org/people/craigsmith/sounds/479651/"),
    "freesound-319782": ("Freesound", "krnd", "sheep chewing gras",
                         "https://freesound.org/people/krnd/sounds/319782/"),
}

# Les voix : chacune est un mouton enregistré, avec ses prises (clé de
# l'enregistrement, début et fin en secondes). Les plus graves (fondamentale
# de 90 à 135 Hz) vont aux béliers, les plus aiguës (320 à 410 Hz) aux
# agneaux. Le sexe des moutons enregistrés n'est pas connu : c'est un choix.
VOIX = {
    "belier-a": ("male", [("freesound-172712", 0.55, 1.95)]),
    "belier-b": ("male", [("freesound-471162", 11.10, 12.90), ("freesound-471162", 13.20, 14.90)]),
    "belier-c": ("male", [("freesound-471162", 0.40, 1.90), ("freesound-471162", 2.90, 3.80)]),
    "belier-d": ("male", [("freesound-471162", 15.30, 16.80), ("freesound-471162", 17.30, 18.40)]),
    "belier-e": ("male", [("bigsoundbank-2344", 0.0, 0.88), ("bigsoundbank-2346", 0.0, 0.80),
                          ("bigsoundbank-2347", 0.0, 0.91)]),
    "brebis-a": ("female", [("freesound-210511", 1.27, 2.42), ("freesound-210511", 21.62, 22.80),
                            ("freesound-210511", 28.83, 29.91)]),
    "brebis-b": ("female", [("freesound-644830", 0.16, 1.60), ("freesound-644830", 2.42, 4.21),
                            ("freesound-644830", 7.10, 8.07)]),
    "brebis-c": ("female", [("freesound-669872", 1.00, 1.65)]),
    "brebis-d": ("female", [("freesound-710297", 0.00, 1.50), ("freesound-710298", 0.00, 1.15),
                            ("freesound-710299", 0.00, 1.85)]),
    "agneau-a": ("lamb", [("freesound-488573", 23.50, 25.05), ("freesound-488573", 15.05, 16.30),
                          ("freesound-488573", 6.70, 7.85)]),
    "agneau-b": ("lamb", [("freesound-428103", 1.00, 2.60), ("freesound-428103", 4.10, 5.20),
                          ("freesound-428103", 17.20, 18.00)]),
    "agneau-c": ("lamb", [("freesound-266688", 0.18, 1.24), ("freesound-266688", 7.55, 8.60),
                          ("freesound-266689", 0.85, 2.00)]),
    "agneau-d": ("lamb", [("freesound-479651", 7.10, 7.90), ("freesound-479651", 12.50, 13.30),
                          ("freesound-479651", 17.90, 18.70)]),
}

# Le broutage : des moutons qui arrachent l'herbe, sans cloche ni bêlement.
BROUTE = [("freesound-319782", 83.00, 85.50), ("freesound-319782", 73.50, 76.00),
          ("freesound-319782", 77.50, 80.00)]

# Qui porte quelles voix : les grandes races, les plus graves ; les petites
# et celles du Nord, les plus aiguës (la brebis norvégienne).
GROUPES = {
    "grandes": {"male": ["belier-a", "belier-b"], "female": ["brebis-a", "brebis-b"],
                "lamb": ["agneau-a", "agneau-c"]},
    "moyennes": {"male": ["belier-c", "belier-e"], "female": ["brebis-b", "brebis-c"],
                 "lamb": ["agneau-b", "agneau-d"]},
    "petites": {"male": ["belier-d", "belier-e"], "female": ["brebis-d", "brebis-c"],
                "lamb": ["agneau-b", "agneau-d"]},
}
# Le floucat, mâle castré, n'est jamais brebis ni agneau : il n'a que des
# voix de bélier.
BELIERS_SEULS = {"floucat"}
RACES = {
    "grandes": ["awassi", "bleu-du-maine", "dorper", "floucat", "lacaune", "merinos-d-arles",
                "nez-noir", "racka", "suffolk", "texel", "thones-et-marthod", "zwartbles"],
    "moyennes": ["badger-face-welsh", "herdwick", "jacob", "karakul", "manech-tete-rousse",
                 "romanov", "scottish-blackface", "solognote", "southdown", "swaledale"],
    "petites": ["gotland", "heidschnucke", "islandais", "landes-de-bretagne", "mouflon-corse",
                "ouessant", "skudde"],
}

# Ce qui coupe sous la voix (Hz) et le niveau visé (dBFS, valeur efficace des
# 200 ms les plus fortes), selon le rôle.
PASSE_HAUT = {"male": 60, "female": 90, "lamb": 150, "broute": 120}
NIVEAU = {"male": -19.0, "female": -19.0, "lamb": -20.0, "broute": -22.0}
CRETE = -3.0
ENTREE, SORTIE = 0.010, 0.060
# Ce que ce script écrit dans `sons/`, et les anciens bêlements qu'il remplace.
SIENS = re.compile(r"^(belier-[a-z]-\d+|brebis-[a-z]-\d+|agneau-[a-z]-\d+|agneau-\d+|mouton-\d+|broute-\d+)\.mp3$")


def lire(dossier: Path, cle: str) -> np.ndarray:
    """L'enregistrement, en mono à 44,1 kHz, en flottants."""
    trouves = sorted(dossier.glob(cle + ".*"))
    if not trouves:
        sys.exit(f"manque {cle}.* dans {dossier} : {SOURCES[cle][3]}")
    if len(trouves) > 1:
        noms = ", ".join(f.name for f in trouves)
        sys.exit(f"{cle} : plusieurs fichiers ({noms}) ; ne garder que l'original")
    brut = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(trouves[0]), "-ac", "1", "-ar", str(SR),
         "-f", "f32le", "-"],
        check=True, capture_output=True,
    ).stdout
    return np.frombuffer(brut, dtype="<f4").astype(np.float64)


def prise(x: np.ndarray, debut: float, fin: float, role: str) -> np.ndarray:
    """Une prise : le passe-haut sur un peu plus large, la coupe, les fondus,
    le niveau."""
    marge = int(0.2 * SR)
    a, b = int(debut * SR), min(len(x), int(fin * SR))
    gauche = max(0, a - marge)
    sos = butter(2, PASSE_HAUT[role], "highpass", fs=SR, output="sos")
    large = sosfiltfilt(sos, x[gauche:b + marge])
    y = large[a - gauche:b - gauche].copy()
    n_in, n_out = int(ENTREE * SR), int(SORTIE * SR)
    y[:n_in] *= 0.5 * (1 - np.cos(np.linspace(0, np.pi, n_in)))
    y[-n_out:] *= 0.5 * (1 + np.cos(np.linspace(0, np.pi, n_out)))
    w = int(0.2 * SR)
    energie = np.convolve(y**2, np.ones(w) / w, mode="valid")
    gain = 10 ** ((NIVEAU[role] - 10 * np.log10(energie.max() + 1e-20)) / 20)
    crete = np.abs(y).max() * gain
    if crete > 10 ** (CRETE / 20):
        gain *= 10 ** (CRETE / 20) / crete
    return y * gain


def ecrire_mp3(y: np.ndarray, chemin: Path) -> None:
    with tempfile.TemporaryDirectory() as dossier:
        wav = Path(dossier) / "prise.wav"
        with wave.open(str(wav), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(SR)
            w.writeframes((np.clip(y, -1, 1) * 32767).round().astype("<i2").tobytes())
        subprocess.run(
            ["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-ac", "1", "-ar", str(SR),
             "-c:a", "libmp3lame", "-q:a", "4", "-map_metadata", "-1", "-id3v2_version", "0",
             str(chemin)],
            check=True,
        )


def prises(source: Path) -> dict[str, list[np.ndarray]]:
    """Chaque voix et le broutage, coupés et réglés : nom → prises."""
    lus = {}

    def couper(role, liste):
        sortie = []
        for cle, debut, fin in liste:
            if cle not in lus:
                lus[cle] = lire(source, cle)
            sortie.append(prise(lus[cle], debut, fin, role))
        return sortie

    tout = {nom: couper(role, liste) for nom, (role, liste) in VOIX.items()}
    tout["broute"] = couper("broute", BROUTE)
    return tout


def toml_liste(noms: list[str]) -> str:
    return "[" + ", ".join(f'"{n}"' for n in noms) + "]"


def ligne_bele(roles: dict, ancienne: str) -> str:
    """La nouvelle ligne `bele` : une liste par voix, le volume et la bouche
    de l'ancienne. Les prises de tous (`files`) sont celles des brebis (des
    béliers pour qui n'a qu'eux)."""
    volume = re.search(r"volume = ([0-9.]+)", ancienne).group(1)
    bouche = re.search(r"mouth = (true|false)", ancienne).group(1)

    def fichiers(nom):
        return [f"sons/{nom}-{i}.mp3" for i in range(1, len(VOIX[nom][1]) + 1)]

    tous = [f for nom in roles.get("female", roles["male"]) for f in fichiers(nom)]
    parties = [f"files = {toml_liste(tous)}"]
    for role in ("male", "female", "lamb"):
        if role in roles:
            parties.append(f"{role} = [" + ", ".join(toml_liste(fichiers(nom)) for nom in roles[role]) + "]")
    return f"bele = {{ {', '.join(parties)}, volume = {volume}, mouth = {bouche} }}"


def ligne_broute(ancienne: str) -> str:
    volume = re.search(r"volume = ([0-9.]+)", ancienne).group(1)
    noms = [f"sons/broute-{i}.mp3" for i in range(1, len(BROUTE) + 1)]
    return f"broute = {{ files = {toml_liste(noms)}, volume = {volume} }}"


def repartir(tout: dict) -> None:
    """Chaque race reçoit les prises de son groupe ; son `pet.toml` les nomme."""
    for nom_groupe, races in RACES.items():
        groupe = GROUPES[nom_groupe]
        for race in races:
            roles = {"male": groupe["male"]} if race in BELIERS_SEULS else groupe
            dossier = RACINE / "pets" / race
            sons = dossier / "sons"
            for vieux in sons.iterdir():
                if SIENS.match(vieux.name):
                    vieux.unlink()
            for role in roles:
                for nom in roles[role]:
                    for i, y in enumerate(tout[nom], start=1):
                        ecrire_mp3(y, sons / f"{nom}-{i}.mp3")
            for i, y in enumerate(tout["broute"], start=1):
                ecrire_mp3(y, sons / f"broute-{i}.mp3")
            toml = dossier / "pet.toml"
            lignes = toml.read_text(encoding="utf-8").split("\n")
            for k, ligne in enumerate(lignes):
                if ligne.startswith("bele = "):
                    lignes[k] = ligne_bele(roles, ligne)
                elif ligne.startswith("broute = "):
                    lignes[k] = ligne_broute(ligne)
            toml.write_text("\n".join(lignes), encoding="utf-8")
            print(race, nom_groupe)


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    tout = prises(Path(sys.argv[1]))
    if len(sys.argv) > 2:
        dossier = Path(sys.argv[2])
        dossier.mkdir(parents=True, exist_ok=True)
        for nom, liste in tout.items():
            for i, y in enumerate(liste, start=1):
                chemin = dossier / f"{nom}-{i}.mp3"
                ecrire_mp3(y, chemin)
                print(chemin)
        return
    repartir(tout)


if __name__ == "__main__":
    main()
