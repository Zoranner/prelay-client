#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use std::path::Path;
#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
use tempfile::tempdir;

#[cfg(windows)]
use super::install::install_directory_has_process;
use super::install::installer_arguments;
#[cfg(windows)]
use super::install::path_is_within_install_dir;

#[test]
fn uses_inno_silent_install_arguments() {
    assert_eq!(
        installer_arguments(),
        vec!["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"]
    );
}

#[cfg(windows)]
#[test]
fn process_path_must_be_inside_the_install_directory() {
    let install_dir = Path::new(r"C:\Users\me\AppData\Local\Programs\ChatGPT");

    assert!(path_is_within_install_dir(
        Path::new(r"C:\Users\me\AppData\Local\Programs\ChatGPT\app\ChatGPT.exe"),
        install_dir
    ));
    assert!(path_is_within_install_dir(
        Path::new(
            r"C:\Users\me\AppData\Local\Programs\ChatGPT\app\resources\cua_node\bin\node_repl.exe"
        ),
        install_dir
    ));
    assert!(path_is_within_install_dir(
        Path::new(r"c:\users\me\appdata\local\programs\chatgpt\app\resources\codex.exe"),
        install_dir
    ));
    assert!(!path_is_within_install_dir(
        Path::new(r"C:\Users\me\AppData\Local\Programs\ChatGPT2\app\ChatGPT.exe"),
        install_dir
    ));
    assert!(!path_is_within_install_dir(
        Path::new(r"C:\Tools\codex.exe"),
        install_dir
    ));
}

#[cfg(windows)]
#[test]
fn finds_a_running_process_from_its_install_directory() {
    let executable = std::env::current_exe().expect("current test executable");
    let install_dir = executable.parent().expect("test executable directory");
    assert!(install_directory_has_process(install_dir).expect("enumerate processes"));

    let unrelated = tempdir().expect("unrelated temp directory");
    assert!(!install_directory_has_process(unrelated.path()).expect("enumerate processes"));
}

#[cfg(windows)]
fn create_junction(link: &Path, target: &Path) {
    let status = Command::new("cmd")
        .arg("/C")
        .raw_arg(format!(
            "mklink /J \"{}\" \"{}\"",
            link.display(),
            target.display()
        ))
        .status()
        .expect("run mklink");
    assert!(
        status.success(),
        "failed to create junction {} -> {}",
        link.display(),
        target.display()
    );
}

#[cfg(windows)]
#[test]
fn resolves_junction_paths_when_comparing_install_directory() {
    let install = tempdir().expect("install directory");
    let executable = install.path().join("app").join("node_repl.exe");
    std::fs::create_dir_all(executable.parent().expect("app directory")).expect("create app dir");
    std::fs::write(&executable, b"stub").expect("write executable");

    let link_parent = tempdir().expect("junction parent");
    let link = link_parent.path().join("ChatGPT");
    create_junction(&link, install.path());

    assert!(path_is_within_install_dir(&executable, &link));
    assert!(path_is_within_install_dir(
        &link.join("app").join("node_repl.exe"),
        install.path()
    ));

    std::fs::remove_dir(&link).expect("remove junction");
}

#[cfg(windows)]
#[test]
fn finds_a_running_process_through_a_junction_install_directory() {
    let executable = std::env::current_exe().expect("current test executable");
    let install_dir = executable.parent().expect("test executable directory");

    let link_parent = tempdir().expect("junction parent");
    let link = link_parent.path().join("ChatGPT");
    create_junction(&link, install_dir);

    assert!(install_directory_has_process(&link).expect("enumerate processes"));

    std::fs::remove_dir(&link).expect("remove junction");
}
