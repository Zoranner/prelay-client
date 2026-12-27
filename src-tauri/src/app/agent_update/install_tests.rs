#[cfg(windows)]
use std::path::Path;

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
