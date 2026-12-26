//! The install scripts, against a local server in place of GitHub.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "https://github.com/mijak99/devkit";

#[cfg(windows)]
mod platform {
    pub const SCRIPT: &str = include_str!("../../../install/install.ps1");
    pub const TARGET: &str = "x86_64-pc-windows-msvc";
    pub const EXT: &str = "zip";
    pub const EXE: &str = "devkit.exe";
    pub const FOLDER: &str = "Programs/devkit";
}
#[cfg(not(windows))]
mod platform {
    pub const SCRIPT: &str = include_str!("../../../install/install.sh");
    pub const TARGET: &str = if cfg!(target_os = "macos") {
        "aarch64-apple-darwin"
    } else {
        "x86_64-unknown-linux-musl"
    };
    pub const EXT: &str = "tar.gz";
    pub const EXE: &str = "devkit";
    pub const FOLDER: &str = ".local/bin";
}
use platform::*;

fn system32(program: &str) -> PathBuf {
    Path::new(&std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join(program)
}

fn archive_name(version: &str) -> String {
    format!("devkit-{version}-{TARGET}.{EXT}")
}

/// An archive as release.yml packs it, holding this build's binary.
fn pack(version: &str) -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    let name = format!("devkit-{version}-{TARGET}");
    fs::create_dir(dir.path().join(&name)).unwrap();
    fs::copy(
        env!("CARGO_BIN_EXE_devkit"),
        dir.path().join(&name).join(EXE),
    )
    .unwrap();
    let archive = archive_name(version);
    let mut tar = if cfg!(windows) {
        let mut tar = Command::new(system32("tar.exe"));
        tar.args(["-a", "-cf"]);
        tar
    } else {
        let mut tar = Command::new("tar");
        tar.arg("-czf");
        tar
    };
    let status = tar.args([&archive, &name]).current_dir(&dir).status();
    assert!(status.unwrap().success());
    fs::read(dir.path().join(archive)).unwrap()
}

fn good_archive() -> Vec<u8> {
    static ARCHIVE: OnceLock<Vec<u8>> = OnceLock::new();
    ARCHIVE.get_or_init(|| pack(VERSION)).clone()
}

fn sha256(bytes: &[u8]) -> String {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file");
    fs::write(&file, bytes).unwrap();
    let out = if cfg!(windows) {
        Command::new(system32("certutil.exe"))
            .arg("-hashfile")
            .arg(&file)
            .arg("SHA256")
            .output()
    } else {
        Command::new("sh")
            .args(["-c", "sha256sum \"$0\" 2>/dev/null || shasum -a 256 \"$0\""])
            .arg(&file)
            .output()
    };
    String::from_utf8_lossy(&out.unwrap().stdout)
        .split_whitespace()
        .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap()
        .to_string()
}

type Files = HashMap<String, Vec<u8>>;

/// The latest release: one archive and the checksum listed for it.
fn release(version: &str, archive: Vec<u8>, sum: &str) -> Files {
    let name = archive_name(version);
    let sums = format!("{sum}  {name}\n").into_bytes();
    HashMap::from([
        ("/releases/latest/download/SHA256SUMS".into(), sums.clone()),
        (format!("/releases/download/v{version}/SHA256SUMS"), sums),
        (format!("/releases/download/v{version}/{name}"), archive),
    ])
}

fn good_release() -> Files {
    let archive = good_archive();
    let sum = sha256(&archive);
    release(VERSION, archive, &sum)
}

/// A user's home folder, and a server standing in for GitHub.
struct Machine {
    home: tempfile::TempDir,
    script: String,
    #[cfg(windows)]
    key: String,
}

impl Machine {
    fn new(files: Files) -> Self {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.server_addr().to_ip().unwrap());
        std::thread::spawn(move || {
            for request in server.incoming_requests() {
                let _ = match files.get(request.url()) {
                    Some(bytes) => {
                        request.respond(tiny_http::Response::from_data(bytes.as_slice()))
                    }
                    None => request.respond(tiny_http::Response::empty(404)),
                };
            }
        });
        let home = tempfile::tempdir().unwrap();
        let mut script = SCRIPT.to_string();
        let mut rewrite = |from: &str, to: &str| {
            assert!(script.contains(from), "the script has no {from}");
            script = script.replace(from, to);
        };
        rewrite(REPO, &url);
        rewrite("'=https'", "'=http'");
        // Never the PATH of the person running the tests.
        #[cfg(windows)]
        let key = format!(
            "Software\\devkit-install-test-{}",
            home.path().file_name().unwrap().to_string_lossy()
        );
        #[cfg(windows)]
        rewrite(
            "$environmentKey = 'Environment'",
            &format!("$environmentKey = '{key}'"),
        );
        Machine {
            home,
            script,
            #[cfg(windows)]
            key,
        }
    }

    fn folder(&self) -> PathBuf {
        self.home.path().join(FOLDER)
    }

    fn installed(&self) -> PathBuf {
        self.folder().join(EXE)
    }

    fn files(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.folder()) else {
            return Vec::new();
        };
        entries
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect()
    }

    /// Puts a file that is not a devkit where devkit is installed.
    fn install_old(&self) {
        fs::create_dir_all(self.folder()).unwrap();
        fs::write(self.installed(), "old").unwrap();
    }

    #[track_caller]
    fn assert_old_untouched(&self) {
        assert_eq!(self.files(), [EXE]);
        assert_eq!(fs::read(self.installed()).unwrap(), b"old");
    }

    fn run(&self, env: &[(&str, &str)]) -> Output {
        self.run_script(&self.script, env)
    }

    #[cfg(windows)]
    fn run_script(&self, script: &str, env: &[(&str, &str)]) -> Output {
        let file = self.home.path().join("install.ps1");
        fs::write(&file, script).unwrap();
        let root = std::env::var("SystemRoot").unwrap();
        Command::new(system32("WindowsPowerShell/v1.0/powershell.exe"))
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"])
            .arg(format!("Get-Content -Raw '{}' | iex", file.display()))
            .env("LOCALAPPDATA", self.home.path())
            .env("PATH", format!("{root}\\System32;{root}"))
            .env("NO_PROXY", "127.0.0.1")
            .env_remove("DEVKIT_VERSION")
            // Set by PowerShell 7, whose modules Windows PowerShell cannot load.
            .env_remove("PSModulePath")
            .envs(env.iter().copied())
            .output()
            .unwrap()
    }

    /// uname is a stand-in, so that the platform does not depend on the
    /// machine running the tests.
    #[cfg(not(windows))]
    fn run_script(&self, script: &str, env: &[(&str, &str)]) -> Output {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        let bin = self.home.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let os = if cfg!(target_os = "macos") {
            "Darwin"
        } else {
            "Linux"
        };
        let cpu = TARGET.split('-').next().unwrap();
        let uname = bin.join("uname");
        fs::write(
            &uname,
            format!(
                "#!/bin/sh\nif [ $1 = -s ]; then echo ${{TEST_OS:-{os}}}; else echo ${{TEST_CPU:-{cpu}}}; fi\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&uname, fs::Permissions::from_mode(0o755)).unwrap();
        let mut child = Command::new("sh")
            .env("HOME", self.home.path())
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display()),
            )
            .env("NO_PROXY", "127.0.0.1")
            .env_remove("DEVKIT_VERSION")
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // The shell may stop reading when the script fails.
        let _ = child.stdin.take().unwrap().write_all(script.as_bytes());
        child.wait_with_output().unwrap()
    }
}

#[cfg(windows)]
impl Drop for Machine {
    fn drop(&mut self) {
        reg(&["delete", &format!("HKCU\\{}", self.key), "/f"]);
    }
}

#[cfg(windows)]
fn reg(args: &[&str]) -> String {
    let out = Command::new(system32("reg.exe"))
        .args(args)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn text(out: &Output) -> String {
    let all = [out.stdout.as_slice(), out.stderr.as_slice()].concat();
    // PowerShell wraps error messages at the width of the console.
    String::from_utf8_lossy(&all)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[track_caller]
fn succeeds(out: &Output) -> String {
    assert!(out.status.success(), "{}", text(out));
    text(out)
}

#[track_caller]
fn fails(out: &Output, reason: &str) {
    assert!(!out.status.success(), "{}", text(out));
    assert!(text(out).contains(reason), "{}", text(out));
}

fn version_of(exe: &Path) -> String {
    let out = Command::new(exe).arg("--version").output().unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

// INST-001, INST-005
#[test]
fn installs_the_latest_release_for_the_user() {
    let machine = Machine::new(good_release());
    let said = succeeds(&machine.run(&[]));
    assert_eq!(
        version_of(&machine.installed()),
        format!("devkit {VERSION}")
    );
    assert_eq!(machine.files(), [EXE]);
    assert!(
        said.contains(&format!("Installed devkit {VERSION}: ")),
        "{said}"
    );
    let path = machine.installed().display().to_string().replace('/', "\\");
    assert!(said.replace('/', "\\").contains(&path), "{said}");
}

// INST-002
#[test]
fn installs_a_named_version() {
    let mut files = good_release();
    files.remove("/releases/latest/download/SHA256SUMS");
    let machine = Machine::new(files);
    machine.install_old();
    fails(&machine.run(&[("DEVKIT_VERSION", "9.9.9")]), "9.9.9");
    fails(
        &machine.run(&[("DEVKIT_VERSION", "../x")]),
        "not a version such as",
    );
    machine.assert_old_untouched();
    succeeds(&machine.run(&[("DEVKIT_VERSION", &format!("v{VERSION}"))]));
    assert_eq!(
        version_of(&machine.installed()),
        format!("devkit {VERSION}")
    );
}

// INST-003
#[test]
fn an_unsupported_platform_changes_nothing() {
    let machine = Machine::new(good_release());
    machine.install_old();
    let other = if cfg!(windows) {
        vec![
            ("PROCESSOR_ARCHITECTURE", "x86"),
            ("PROCESSOR_ARCHITEW6432", ""),
        ]
    } else {
        vec![("TEST_OS", "FreeBSD")]
    };
    fails(&machine.run(&other), "build it from source");
    machine.assert_old_untouched();
}

// INST-004
#[test]
fn an_archive_that_fails_its_checksum_is_not_installed() {
    let wrong = "0".repeat(64);
    let machine = Machine::new(release(VERSION, good_archive(), &wrong));
    machine.install_old();
    fails(&machine.run(&[]), "checksum");
    machine.assert_old_untouched();

    let mut files = good_release();
    files.insert(
        "/releases/latest/download/SHA256SUMS".into(),
        format!("{wrong}  another-file\n").into_bytes(),
    );
    let machine = Machine::new(files);
    machine.install_old();
    fails(&machine.run(&[]), "no checksum");
    machine.assert_old_untouched();
}

// INST-004: the scripts' own settings, which the other tests rewrite.
#[test]
fn downloads_use_https_only() {
    assert!(!SCRIPT.contains("http://"));
    assert_eq!(SCRIPT.matches("curl -fsSL --proto '=https'").count(), 1);
}

// INST-006
#[test]
fn a_binary_that_is_not_the_expected_one_is_not_installed() {
    let archive = pack("9.9.9");
    let sum = sha256(&archive);
    let machine = Machine::new(release("9.9.9", archive, &sum));
    machine.install_old();
    fails(&machine.run(&[]), "not devkit 9.9.9");
    machine.assert_old_untouched();
}

// INST-006
#[test]
fn part_of_the_script_does_nothing() {
    let machine = Machine::new(good_release());
    machine.install_old();
    let end = machine.script.trim_end().rfind('\n').unwrap();
    // Starting a PowerShell takes long, so it gets fewer cuts.
    let cuts = if cfg!(windows) { 8 } else { 60 };
    for i in 1..=cuts {
        machine.run_script(&machine.script[..end * i / cuts], &[]);
        machine.assert_old_untouched();
    }
}

// INST-006
#[cfg(not(windows))]
#[test]
fn a_run_interrupted_at_the_swap_leaves_the_old_devkit() {
    use std::os::unix::fs::PermissionsExt;
    let machine = Machine::new(good_release());
    machine.install_old();
    // A stand-in mv that interrupts the script instead of moving the file.
    let mv = machine.home.path().join("bin/mv");
    fs::create_dir_all(mv.parent().unwrap()).unwrap();
    fs::write(&mv, "#!/bin/sh\nkill -TERM $PPID\n").unwrap();
    fs::set_permissions(&mv, fs::Permissions::from_mode(0o755)).unwrap();
    let out = machine.run(&[]);
    assert!(!out.status.success(), "{}", text(&out));
    machine.assert_old_untouched();
}

// INST-006
#[cfg(windows)]
#[test]
fn a_swap_that_fails_leaves_the_old_devkit() {
    use std::os::windows::fs::OpenOptionsExt;
    let machine = Machine::new(good_release());
    machine.install_old();
    // Others may read the file, but not rename or delete it.
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(machine.installed())
        .unwrap();
    let out = machine.run(&[]);
    assert!(!out.status.success(), "{}", text(&out));
    drop(held);
    machine.assert_old_untouched();
}

// INST-007
#[test]
fn upgrades_while_devkit_runs() {
    let machine = Machine::new(good_release());
    fs::create_dir_all(machine.folder()).unwrap();
    // Programs that wait for input.
    let mut old = if cfg!(windows) {
        fs::copy(system32("findstr.exe"), machine.installed()).unwrap();
        let mut old = Command::new(machine.installed());
        old.arg("x");
        old
    } else {
        fs::write(machine.installed(), "read line\n").unwrap();
        let mut old = Command::new("sh");
        old.arg(machine.installed());
        old
    };
    let mut old = old.stdin(Stdio::piped()).spawn().unwrap();
    succeeds(&machine.run(&[]));
    assert!(old.try_wait().unwrap().is_none(), "the old devkit stopped");
    assert_eq!(
        version_of(&machine.installed()),
        format!("devkit {VERSION}")
    );
    old.kill().unwrap();
    old.wait().unwrap();
    succeeds(&machine.run(&[]));
    assert_eq!(machine.files(), [EXE]);
}

// INST-008
#[cfg(not(windows))]
#[test]
fn says_how_to_reach_devkit() {
    use std::os::unix::fs::PermissionsExt;
    let machine = Machine::new(good_release());
    let said = succeeds(&machine.run(&[]));
    assert!(said.contains("export PATH="), "{said}");
    let mut home: Vec<_> = fs::read_dir(machine.home.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    home.sort();
    assert_eq!(home, [".local", "bin"], "shell configuration was written");

    let other = machine.home.path().join("bin/devkit");
    fs::write(&other, "").unwrap();
    fs::set_permissions(&other, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}:/usr/bin:/bin:/usr/sbin:/sbin",
        machine.home.path().join("bin").display(),
        machine.folder().display()
    );
    let said = succeeds(&machine.run(&[("PATH", &path)]));
    assert!(!said.contains("export PATH="), "{said}");
    assert!(
        said.contains(&format!("comes first on your PATH: {}", other.display())),
        "{said}"
    );
}

// INST-008
#[cfg(windows)]
#[test]
fn adds_devkit_to_the_path_once() {
    let machine = Machine::new(good_release());
    let key = format!("HKCU\\{}", machine.key);
    reg(&[
        "add",
        &key,
        "/v",
        "Path",
        "/t",
        "REG_EXPAND_SZ",
        "/d",
        "%USERPROFILE%\\x;",
        "/f",
    ]);
    let said = succeeds(&machine.run(&[]));
    assert!(said.contains("to your PATH"), "{said}");
    let folder = machine.folder().display().to_string().replace('/', "\\");
    let expected = format!("REG_EXPAND_SZ    %USERPROFILE%\\x;{folder}");
    let query = || reg(&["query", &key, "/v", "Path"]);
    assert_eq!(
        query().trim_end().rsplit("Path    ").next(),
        Some(&*expected)
    );

    let other = tempfile::tempdir().unwrap();
    fs::write(other.path().join(EXE), "").unwrap();
    let root = std::env::var("SystemRoot").unwrap();
    let path = format!("{};{root}\\System32", other.path().display());
    let said = succeeds(&machine.run(&[("PATH", &path)]));
    assert!(!said.contains("to your PATH."), "{said}");
    assert!(said.contains("another devkit comes first"), "{said}");
    assert_eq!(
        query().trim_end().rsplit("Path    ").next(),
        Some(&*expected)
    );
}

// INST-009: only GitHub can make the attestation, so this checks that the
// workflow asks for one of every published file.
#[test]
fn the_release_workflow_attests_what_it_publishes() {
    let workflow = include_str!("../../../.github/workflows/release.yml");
    let copy = workflow.find("cp install/install.sh install/install.ps1 dist/");
    let attest = workflow.find("uses: actions/attest@");
    let publish = workflow.find("gh release create \"$TAG\" dist/*");
    assert!(copy.is_some() && copy < attest && attest < publish);
    assert!(workflow.contains("subject-path: dist/*"));
}
