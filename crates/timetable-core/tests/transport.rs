//! The daemon's socket end to end: bind, connect, one line each way. On
//! Windows this is the localhost port and its token.

use std::io::{BufRead, BufReader, Write};
use timetable_core::transport;

#[test]
fn round_trip_and_one_daemon() {
    let dir = std::env::temp_dir().join(format!("timetable-transport-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // This test binary has no other test, so the variable is ours alone.
    std::env::set_var("TIMETABLE_RUNTIME_DIR", &dir);

    let listener = transport::Listener::bind().expect("bind");
    // A second daemon finds the lock taken.
    let second = transport::Listener::bind();
    assert!(second.is_err(), "a second daemon bound the socket");
    assert!(format!("{:#}", second.err().unwrap()).contains("already running"));

    let server = std::thread::spawn(move || {
        // A client that shows the right credentials, then one that does not
        // (Windows only: a Unix socket's file mode does the checking).
        let mut served = 0;
        for _ in 0..if cfg!(windows) { 2 } else { 1 } {
            let incoming = listener.accept().expect("accept");
            let Some(stream) = incoming.authorize() else {
                continue;
            };
            let mut w = stream.try_clone().unwrap();
            let mut line = String::new();
            BufReader::new(stream).read_line(&mut line).unwrap();
            w.write_all(format!("echo {line}").as_bytes()).unwrap();
            served += 1;
        }
        served
    });

    let mut s = transport::connect().expect("connect");
    s.write_all(b"ping\n").unwrap();
    let mut reply = String::new();
    BufReader::new(s).read_line(&mut reply).unwrap();
    assert_eq!(reply, "echo ping\n");

    #[cfg(windows)]
    {
        let text = std::fs::read_to_string(timetable_core::paths::socket_path()).unwrap();
        let port: u16 = text.split_whitespace().next().unwrap().parse().unwrap();
        let mut bad = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        bad.write_all(b"AUTH wrong\nping\n").unwrap();
        let mut out = String::new();
        let _ = BufReader::new(bad).read_line(&mut out);
        assert_eq!(out, "", "a client with the wrong token got an answer");
    }

    assert_eq!(server.join().unwrap(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}
