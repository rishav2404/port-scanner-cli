## Port Scanner/Sniffer CLI Tool

- `cargo run -- -h` (or `--help` / `-help`) -> Show help message.
- `cargo run -- <IP>` -> Scan all ports on `<IP>` using the default 4 threads.
- `cargo run -- -j <THREADS> <IP>` -> Scan all ports on `<IP>` using `<THREADS>` threads.
- Note: `--` separates `cargo run` flags from the arguments passed to `port-scanner-cli`.

