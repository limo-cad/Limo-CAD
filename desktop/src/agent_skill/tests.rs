use super::*;
use Command::*;

fn profile(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("limo-skill-{name}-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    path
}

#[test]
fn all_default_clients_have_an_opt_in_lifecycle() {
    let home = profile("clients");
    let list = List.apply(&home, "", "").unwrap();
    assert_eq!(list.as_array().unwrap().len(), 5);
    assert!(list
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c["profile_found"] == false));
    for client in CLIENTS {
        let dir = home.join(client.2).join("limo-cad");
        let file = dir.join(FILE);
        let apply =
            |cmd: Command, text: &str| cmd.apply(&home, text, "test").unwrap()["action"].clone();
        assert_eq!(apply(Preview(client), "old"), "install");
        assert_eq!(apply(Remove(client), ""), "absent");
        assert!(!dir.parent().unwrap().exists());
        assert_eq!(apply(Install(client), "old"), "install");
        assert_eq!(apply(Install(client), "old"), "unchanged");
        assert_eq!(apply(Preview(client), "new"), "update");
        assert_eq!(fs::read_to_string(&file).unwrap(), "old");
        fs::write(dir.with_file_name("sibling"), "keep").unwrap();
        assert_eq!(apply(Install(client), "new"), "update");
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");
        assert_eq!(apply(Remove(client), "new"), "remove");
        assert!(!dir.exists());
        assert_eq!(
            fs::read_to_string(dir.with_file_name("sibling")).unwrap(),
            "keep"
        );
    }
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn preserve_unmanaged_edits_extras_bad_receipts_and_incomplete_transactions() {
    let home = profile("conflict");
    let client = &CLIENTS[1];
    let dir = home.join(client.2).join("limo-cad");
    let file = dir.join(FILE);
    let receipt = dir.join(RECEIPT);
    let refuse = || {
        for command in [Install(client), Remove(client)] {
            assert!(command.apply(&home, "new", "2").is_err());
        }
    };
    fs::create_dir_all(&dir).unwrap();
    fs::write(&file, "mine").unwrap();
    refuse();
    assert_eq!(fs::read_to_string(&file).unwrap(), "mine");
    fs::remove_file(&file).unwrap();
    fs::remove_dir(&dir).unwrap();
    Install(client).apply(&home, "old", "1").unwrap();
    let lock = dir.with_file_name(".limo-cad-update");
    fs::create_dir(&lock).unwrap();
    refuse();
    fs::remove_dir(lock).unwrap();
    fs::write(dir.join("notes.md"), "keep").unwrap();
    refuse();
    fs::remove_file(dir.join("notes.md")).unwrap();
    fs::write(&file, "edited").unwrap();
    refuse();
    assert_eq!(fs::read_to_string(&file).unwrap(), "edited");
    fs::write(&file, "old").unwrap();
    fs::write(&receipt, "{}").unwrap();
    refuse();
    assert_eq!(fs::read_to_string(&file).unwrap(), "old");
    fs::remove_dir_all(home).unwrap();
}

#[cfg(unix)]
#[test]
fn never_write_through_linked_directories() {
    let home = profile("link");
    std::os::unix::fs::symlink(&home, home.join(".cursor")).unwrap();
    assert!(Install(&CLIENTS[1]).apply(&home, "new", "build").is_err());
    assert!(!home.join("skills").exists());
    fs::remove_dir_all(home).unwrap();
}
