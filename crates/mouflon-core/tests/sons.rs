//! Le pack du mouflon charge ses appels et les transmet au lecteur sans
//! ouvrir la mâchoire pour un souffle nasal.

use std::path::Path;
use std::sync::Arc;

use mouflon_core::{Input, Pet, PetEvent, Rect, Screen, TICK, World, load_pet};

fn world() -> World {
    World::new(vec![Screen {
        frame: Rect::new(0.0, 0.0, 1440.0, 900.0),
        usable: Rect::new(0.0, 25.0, 1440.0, 800.0),
        scale: 2.0,
    }])
}

#[test]
fn the_mouflons_pack_loads_its_own_alarm_and_courtship_calls() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pets/mouflon-corse");
    let def = load_pet(&root.join("pet.toml")).expect("le pack se charge");
    for (behavior, name, file) in [
        ("stamp", "alarme", "mouflon-alarme.wav"),
        ("flehmen", "grondement", "mouflon-grondement.wav"),
    ] {
        let index = def
            .sounds
            .iter()
            .position(|sound| sound.name == name)
            .unwrap();
        let sound = &def.sounds[index];
        assert!(!sound.mouth, "le souffle n'ouvre pas la bouche");
        assert_eq!(sound.takes.clips.len(), 1);
        assert_eq!(
            sound.takes.clips[0].as_ref(),
            std::fs::read(root.join("sons").join(file)).unwrap()
        );
        let cues = &def.behaviors[def.behavior_index(behavior).unwrap()].sounds;
        assert_eq!(cues.len(), 1);
        assert_eq!(cues[0].sound, index);
        assert_eq!(cues[0].frame, None);
        assert_eq!(cues[0].chance, 1.0);
    }
}

#[test]
fn stamping_emits_one_alarm_without_opening_the_mouflons_mouth() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pets/mouflon-corse/pet.toml");
    let def = Arc::new(load_pet(&path).unwrap());
    let alarm = def
        .sounds
        .iter()
        .position(|sound| sound.name == "alarme")
        .unwrap();
    let world = world();
    let mut pet = Pet::spawn(0, def, 3, &world, Some(600.0));
    for _ in 0..240 {
        pet.step(TICK, &world, &Input::default());
    }
    // Un éventuel son d'atterrissage a fini : seul le chuintement ci-dessous
    // peut maintenant rouvrir la mâchoire.
    assert!(pet.force("stand"));
    for _ in 0..120 {
        pet.step(TICK, &world, &Input::default());
    }
    pet.take_events();
    assert!(pet.force("stamp"));
    let sounds: Vec<_> = pet
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            PetEvent::Sound { sound, clip } => Some((sound, clip)),
            _ => None,
        })
        .collect();
    assert_eq!(sounds, [(alarm, 0)]);
    for _ in 0..40 {
        pet.step(TICK, &world, &Input::default());
        assert!(pet.view(1.0).pose.jaw < 0.05);
        assert!(
            !pet.take_events()
                .iter()
                .any(|event| matches!(event, PetEvent::Sound { .. }))
        );
    }
}

/// Un mouton dont le bêlement a des prises d'agneau.
fn pack_with_a_lamb_voice(identity: &str, drawings: &str) -> mouflon_core::PetDef {
    mouflon_core::parse_pet_toml(
        &format!(
            r#"
[pet]
id = "sheep"
name = "Mouton"
category = "sheep"
{identity}
[appearance]
rig = "brebis.svg"
height = 40.0
{drawings}
[sounds]
bele = {{ files = ["adulte-1.mp3", "adulte-2.mp3"], lamb = ["agneau.mp3"], volume = 0.7, mouth = true }}
pose = "pose.mp3"

[[behavior]]
name = "stand"
motion = "stand"
duration = [0.5, 1.5]
sound = "bele"
next = "stand"
"#
        ),
        |name: &str| Ok(name.as_bytes().to_vec()),
    )
    .unwrap()
}

/// Les prises d'un son, par leur nom de fichier.
fn clips(def: &mouflon_core::PetDef, name: &str) -> Vec<String> {
    def.sounds
        .iter()
        .find(|sound| sound.name == name)
        .unwrap()
        .takes
        .clips
        .iter()
        .map(|clip| String::from_utf8(clip.to_vec()).unwrap())
        .collect()
}

#[test]
fn a_lamb_bleats_with_its_own_voice_when_the_pack_gives_one() {
    const LAMB: &str = "[appearance.lamb]\nrig = \"agneau.svg\"\nheight = 25.0\n";
    let def = pack_with_a_lamb_voice("", LAMB);
    // Les adultes gardent leur voix ; l'agneau dessiné a la sienne.
    assert_eq!(clips(&def, "bele"), ["adulte-1.mp3", "adulte-2.mp3"]);
    let drawn = def.variant(mouflon_core::Variant::Lamb).unwrap();
    assert_eq!(clips(drawn, "bele"), ["agneau.mp3"]);
    // Un son sans prise d'agneau ne change pas.
    assert_eq!(clips(drawn, "pose"), ["pose.mp3"]);
    // L'agneau que l'app prépare, avec ou sans dessin d'agneau.
    assert_eq!(clips(&def.as_lamb(2.0).unwrap(), "bele"), ["agneau.mp3"]);
    let plain = pack_with_a_lamb_voice("", "");
    assert_eq!(clips(&plain.as_lamb(2.0).unwrap(), "bele"), ["agneau.mp3"]);
    // Un fichier qui déclare un agneau.
    let declared = pack_with_a_lamb_voice("age = \"lamb\"", "");
    assert_eq!(clips(&declared, "bele"), ["agneau.mp3"]);
    // La voix reste la sienne (`mouth`), au même volume.
    let voice = &drawn.sounds[drawn.sounds.iter().position(|s| s.name == "bele").unwrap()];
    assert!(voice.mouth && (voice.volume - 0.7).abs() < 1e-6);
}

/// Chaque race du dépôt a ses voix (`tools/audio/voix.py`) : deux béliers,
/// deux brebis et deux agneaux enregistrés, chacun avec ses prises, et
/// l'agneau n'a jamais la voix d'un adulte.
#[test]
fn every_breed_of_the_repository_has_the_voices_of_two_rams_two_ewes_and_two_lambs() {
    let pets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pets");
    let mut breeds = 0;
    for entry in std::fs::read_dir(&pets).unwrap() {
        let dir = entry.unwrap().path();
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        if !dir.join("pet.toml").is_file() {
            continue;
        }
        breeds += 1;
        let def = load_pet(&dir.join("pet.toml")).unwrap();
        let bele = def.sounds.iter().find(|s| s.name == "bele").expect(&name);
        assert_eq!(bele.male.voices.len(), 2, "{name} : béliers");
        // Le floucat, mâle castré, n'est jamais brebis ni agneau.
        if name == "floucat" {
            assert!(bele.female.clips.is_empty() && bele.lamb.clips.is_empty());
            assert_eq!(bele.takes.clips, bele.male.clips);
            continue;
        }
        assert_eq!(bele.female.voices.len(), 2, "{name} : brebis");
        assert_eq!(bele.lamb.voices.len(), 2, "{name} : agneaux");
        for takes in [&bele.male, &bele.female, &bele.lamb] {
            // Chaque voix a ses prises, et aucune prise n'est à deux voix.
            let mut seen = Vec::new();
            for &(from, to) in &takes.voices {
                assert!(from < to, "{name}");
                for clip in &takes.clips[from as usize..to as usize] {
                    assert!(!seen.contains(&clip), "{name}");
                    seen.push(clip);
                }
            }
        }
        for clip in &bele.lamb.clips {
            assert!(
                !bele.male.clips.contains(clip) && !bele.female.clips.contains(clip),
                "{name}"
            );
        }
        // L'agneau de la race parle avec les voix d'agneau.
        let lamb = def.as_lamb(def.lamb_weeks()).expect(&name);
        let voice = lamb.sounds.iter().find(|s| s.name == "bele").expect(&name);
        assert_eq!(voice.takes.clips, bele.lamb.clips, "{name}");
        assert_eq!(voice.takes.voices, bele.lamb.voices, "{name}");
    }
    assert_eq!(breeds, 29);
}

/// Le bélier, la brebis et l'agneau ont chacun leurs prises (`male`,
/// `female`, `lamb`), et ceux qui n'en ont pas ont celles de tous
/// (`files`). Une liste de listes range les prises par individus : chaque
/// animal a toujours la même voix, celle d'un des moutons enregistrés.
#[test]
fn rams_ewes_and_lambs_have_their_own_takes_and_each_pet_keeps_one_voice() {
    let toml = r#"
        [pet]
        id = "voix"
        name = "Voix"
        [appearance]
        rig = "a.svg"
        height = 45.0
        [sounds]
        bele = { files = ["a.mp3"], male = [["b1.mp3", "b2.mp3"], ["c1.mp3"], ["d1.mp3", "d2.mp3", "d3.mp3"]], female = ["e.mp3", "f.mp3"], lamb = ["g.mp3"], mouth = true }
        [[behavior]]
        name = "stand"
        motion = "stand"
        sound = "bele"
    "#;
    let def = mouflon_core::parse_pet_toml(toml, |name: &str| {
        Ok(if name.ends_with(".svg") {
            b"<svg/>".to_vec()
        } else {
            name.as_bytes().to_vec()
        })
    })
    .unwrap();
    let bele = &def.sounds[0];
    let names = |takes: &mouflon_core::Takes| -> Vec<String> {
        takes
            .clips
            .iter()
            .map(|clip| String::from_utf8(clip.to_vec()).unwrap())
            .collect()
    };
    assert_eq!(names(&bele.takes), ["a.mp3"]);
    assert_eq!(
        names(&bele.male),
        ["b1.mp3", "b2.mp3", "c1.mp3", "d1.mp3", "d2.mp3", "d3.mp3"]
    );
    assert_eq!(bele.male.voices, [(0, 2), (2, 3), (3, 6)]);
    // Une liste simple : des prises que tous partagent.
    assert!(bele.female.voices.is_empty());
    use mouflon_core::Sex;
    assert_eq!(names(bele.takes_for(Sex::Male, false)), names(&bele.male));
    assert_eq!(
        names(bele.takes_for(Sex::Female, false)),
        ["e.mp3", "f.mp3"]
    );
    assert_eq!(names(bele.takes_for(Sex::Male, true)), ["g.mp3"]);
    assert_eq!(names(bele.takes_for(Sex::Female, true)), ["g.mp3"]);
    // Chaque bélier garde sa voix, quel que soit le tirage ; à eux tous,
    // ils les font toutes entendre.
    let mut heard = std::collections::BTreeSet::new();
    for who in 0..40u32 {
        let first = bele.male.pick(who, 0).unwrap();
        let voice = bele
            .male
            .voices
            .iter()
            .position(|&(from, to)| (from as usize..to as usize).contains(&first))
            .unwrap();
        for draw in 0..50u32 {
            let clip = bele.male.pick(who, draw).unwrap();
            let (from, to) = bele.male.voices[voice];
            assert!(
                (from as usize..to as usize).contains(&clip),
                "le n° {who} a changé de voix"
            );
        }
        heard.insert(voice);
    }
    assert_eq!(heard.len(), 3, "{heard:?}");
    // Les prises partagées : toutes, au hasard des tirages.
    let shared: std::collections::BTreeSet<usize> = (0..20u32)
        .filter_map(|draw| bele.female.pick(7, draw))
        .collect();
    assert_eq!(shared.len(), 2);
}

/// Une voix vide (une liste vide dans une liste de voix) est refusée.
#[test]
fn a_voice_without_any_file_is_refused() {
    let toml = r#"
        [pet]
        id = "voix"
        name = "Voix"
        [appearance]
        rig = "a.svg"
        height = 45.0
        [sounds]
        bele = { files = ["a.mp3"], male = [["b1.mp3"], []] }
        [[behavior]]
        name = "stand"
        motion = "stand"
    "#;
    let Err(error) = mouflon_core::parse_pet_toml(toml, |name: &str| Ok(name.as_bytes().to_vec()))
    else {
        panic!("une voix sans fichier aurait dû être refusée");
    };
    assert!(
        error.to_string().contains("une voix sans fichier"),
        "{error}"
    );
}

/// Un fichier nommé dans `files` et dans `female` (les prises de tous sont
/// souvent celles des brebis) n'est lu qu'une fois, et gardé une fois.
#[test]
fn a_file_named_twice_in_a_sound_is_read_and_kept_once() {
    let toml = r#"
        [pet]
        id = "voix"
        name = "Voix"
        [appearance]
        rig = "a.svg"
        height = 45.0
        [sounds]
        bele = { files = ["b1.mp3", "b2.mp3"], female = [["./b1.mp3", ".//b2.mp3"]], male = [["r1.mp3"]], mouth = true }
        [[behavior]]
        name = "stand"
        motion = "stand"
    "#;
    let reads = std::cell::RefCell::new(Vec::<String>::new());
    let def = mouflon_core::parse_pet_toml(toml, |name: &str| {
        reads.borrow_mut().push(name.to_owned());
        Ok(name.as_bytes().to_vec())
    })
    .unwrap();
    let mut sounds: Vec<String> = reads
        .into_inner()
        .into_iter()
        .filter(|name| name.ends_with(".mp3"))
        .collect();
    sounds.sort();
    assert_eq!(sounds, ["b1.mp3", "b2.mp3", "r1.mp3"]);
    let bele = def.sounds.iter().find(|s| s.name == "bele").unwrap();
    assert!(Arc::ptr_eq(&bele.takes.clips[0], &bele.female.clips[0]));
    assert!(Arc::ptr_eq(&bele.takes.clips[1], &bele.female.clips[1]));
}

/// Un dossier d'essai, dans le dossier temporaire, effacé à la fin.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("mouflon-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("animal")).unwrap();
        std::fs::write(dir.join("animal/a.svg"), "<svg/>").unwrap();
        Self(dir)
    }

    fn pet(&self) -> std::path::PathBuf {
        self.0.join("animal")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// L'animal du dossier `pet`, dont le bêlement est le fichier `file`.
fn bleating(pet: &Path, file: &str) -> Result<mouflon_core::PetDef, mouflon_core::LoadError> {
    let toml = format!(
        r#"
        [pet]
        id = "voix"
        name = "Voix"
        [appearance]
        rig = "a.svg"
        height = 45.0
        [sounds]
        bele = {{ files = [{file:?}], mouth = true }}
        [[behavior]]
        name = "stand"
        motion = "stand"
        "#
    );
    std::fs::write(pet.join("pet.toml"), toml).unwrap();
    load_pet(&pet.join("pet.toml"))
}

/// Un animal peut venir de n'importe qui : les fichiers qu'il nomme sont
/// dans son dossier, ordinaires, pas trop gros. (Avant, un chemin absolu ou
/// `..` lisaient n'importe quel fichier, et rien ne bornait la lecture.)
#[test]
fn a_pet_reads_only_ordinary_files_of_its_own_folder_and_none_too_big() {
    let scratch = Scratch::new("dossier");
    let pet = scratch.pet();
    std::fs::write(pet.join("b.mp3"), b"son").unwrap();
    std::fs::write(scratch.0.join("dehors.mp3"), b"dehors").unwrap();
    assert!(bleating(&pet, "b.mp3").is_ok());
    assert!(bleating(&pet, "./b.mp3").is_ok());
    let outside = scratch.0.join("dehors.mp3");
    for file in ["../dehors.mp3", outside.to_str().unwrap()] {
        let error = bleating(&pet, file).expect_err(file).to_string();
        assert!(error.contains("son dossier"), "{file} : {error}");
    }
    std::fs::create_dir(pet.join("sons")).unwrap();
    let error = bleating(&pet, "sons").expect_err("un dossier").to_string();
    assert!(error.contains("pas un fichier"), "{error}");
    // Un fichier creux de plus de 64 Mo : refusé sans être lu.
    std::fs::File::create(pet.join("gros.mp3"))
        .unwrap()
        .set_len((64 << 20) + 1)
        .unwrap();
    let error = bleating(&pet, "gros.mp3")
        .expect_err("trop gros")
        .to_string();
    assert!(error.contains("64 Mo"), "{error}");
}

/// Un tube nommé comme un son : refusé tout de suite. (L'ouvrir attendrait
/// sans fin qu'on y écrive, et Mouflon ne démarrerait pas.)
#[cfg(unix)]
#[test]
fn a_pet_naming_a_pipe_is_refused_at_once() {
    let scratch = Scratch::new("tube");
    let pet = scratch.pet();
    let made = std::process::Command::new("mkfifo")
        .arg(pet.join("tube.mp3"))
        .status()
        .expect("mkfifo");
    assert!(made.success());
    let (send, receive) = std::sync::mpsc::channel();
    let folder = pet.clone();
    std::thread::spawn(move || {
        let _ = send.send(
            bleating(&folder, "tube.mp3")
                .map(|_| ())
                .map_err(|e| e.to_string()),
        );
    });
    let result = receive
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("la lecture d'un tube attend sans fin");
    let error = result.expect_err("un tube");
    assert!(error.contains("pas un fichier"), "{error}");
}

/// Une clé mal écrite (`males`) ou `files` oublié : refusé, et dit par son
/// nom. (Avant, la clé mal écrite était ignorée en silence, et l'oubli se
/// disait « aucune forme ne convient ».)
#[test]
fn a_misspelled_or_missing_sound_key_is_named_in_the_error() {
    for (bele, expected) in [
        (r#"{ files = ["b.mp3"], males = [["r.mp3"]] }"#, "males"),
        (r#"{ male = [["r.mp3"]], mouth = true }"#, "files"),
        ("3", "pas : integer"),
    ] {
        let toml = format!(
            r#"
            [pet]
            id = "voix"
            name = "Voix"
            [appearance]
            rig = "a.svg"
            height = 45.0
            [sounds]
            bele = {bele}
            [[behavior]]
            name = "stand"
            motion = "stand"
            "#
        );
        let error = mouflon_core::parse_pet_toml(&toml, |name: &str| Ok(name.as_bytes().to_vec()))
            .expect_err(bele)
            .to_string();
        assert!(error.contains(expected), "{bele} : {error}");
    }
}
