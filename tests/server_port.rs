use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Server {
    child: Child,
    dir: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn free_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn is_listening(port: u16) -> bool {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok()
}

fn wait_until_listening(server: &mut Server, port: u16) -> bool {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if is_listening(port) {
            return true;
        }
        if server.child.try_wait().unwrap().is_some() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

#[test]
fn process_server_port_takes_precedence_over_dotenv() {
    let dotenv_port = free_port();
    let process_port = free_port();

    let dir = std::env::temp_dir().join(format!("test-cekernel-port-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(".env"),
        format!(
            "APP_ENV=local\nDATABASE_URL=sqlite://todos.db?mode=rwc\nSERVER_HOST=127.0.0.1\nSERVER_PORT={dotenv_port}\n"
        ),
    )
    .unwrap();

    let child = Command::new(env!("CARGO_BIN_EXE_test-cekernel"))
        .current_dir(&dir)
        .env("SERVER_PORT", process_port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut server = Server { child, dir };

    assert!(
        wait_until_listening(&mut server, process_port),
        "server should listen on the port given by the process environment"
    );
    assert!(
        !is_listening(dotenv_port),
        "server should not listen on the port written in .env"
    );
}

struct FakeServer {
    dir: PathBuf,
}

impl FakeServer {
    fn pid_file(&self) -> PathBuf {
        self.dir.join("server.pid")
    }
}

impl Drop for FakeServer {
    fn drop(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while !self.pid_file().exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        if let Ok(pid) = std::fs::read_to_string(self.pid_file()) {
            let _ = Command::new("kill").arg(pid.trim()).status();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn dev_mk_run_does_not_hold_the_callers_pipe() {
    use std::io::Read;
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("test-cekernel-run-{}", std::process::id()));
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(dir.join(".env"), "APP_ENV=local\n").unwrap();
    let fake_cargo = bin.join("cargo");
    std::fs::write(
        &fake_cargo,
        "#!/bin/sh\nif [ \"$2\" = \"--\" ]; then exit 0; fi\necho $$ > server.pid\necho fake server output\nexec sleep 30\n",
    )
    .unwrap();
    std::fs::set_permissions(&fake_cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let fake_server = FakeServer { dir };

    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let dev_mk = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("dev.mk");
    let mut make = Command::new("sh")
        .current_dir(&fake_server.dir)
        .env("PATH", path)
        .args(["-c", "make -f \"$0\" run 2>&1"])
        .arg(&dev_mk)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    let mut stdout = make.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut output = String::new();
        let _ = stdout.read_to_string(&mut output);
        let _ = tx.send(output);
    });

    let output = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("`make -f dev.mk run 2>&1 | ...` should reach EOF while the server keeps running");
    let _ = make.wait();

    assert!(
        output.contains("Server starting on"),
        "`make -f dev.mk run` should still print the start message, got:\n{output}"
    );
}

#[test]
fn host_make_run_passes_port_to_dev_mk() {
    let output = Command::new("make")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-n", "run", "PORT=4000"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        stdout.contains("make -f dev.mk run PORT=4000"),
        "host `make run PORT=4000` should pass PORT to dev.mk, got:\n{stdout}"
    );
}
