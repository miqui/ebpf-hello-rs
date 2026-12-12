# ebpf-hello-rs

Minimal eBPF "hello world" in Rust with [Aya](https://aya-rs.dev). A kernel program attached to the
`syscalls:sys_enter_execve` tracepoint logs `Hello from eBPF` with the pid and comm of every
`execve`; a tokio userspace loader loads it and prints the events.

## Prerequisites

- Docker (tested: Docker Desktop on an Apple-silicon Mac, VM kernel `7.0.12-linuxkit`, aarch64)
- `make`
- Internet access on first build (Rust nightly, crates, prebuilt `bpf-linker`)

eBPF needs a Linux kernel, so everything builds and runs in a **privileged** Linux container
(needs `/sys/kernel/btf`, tracefs/debugfs and the `bpf()` syscall). Nothing is required on the host
beyond Docker.

## Architecture

```
ebpf-hello/          userspace loader (aya, aya-log, tokio); build.rs compiles the eBPF crate
ebpf-hello-ebpf/     kernel program (aya-ebpf, aya-log-ebpf), target bpfel-unknown-none, standalone workspace
ebpf-hello-common/   no_std constants shared by both (tracepoint category/name)
docker/entrypoint.sh in-container driver: start loader, run some commands, stop loader
Dockerfile           stage `tools` (pinned nightly + bpf-linker), `build` (fmt check, clippy -D warnings, release build), runtime
```

Flow: `ebpf-hello/build.rs` runs `cargo build --target bpfel-unknown-none -Z build-std=core` for the
eBPF crate and embeds the object with `include_bytes_aligned!`. At runtime the loader attaches the
`TracePoint` program and `aya-log` streams the `info!` records from the perf/ring buffer to `env_logger`.

The toolchain is pinned in `rust-toolchain.toml` (`nightly-2025-11-01`, needed for `-Z build-std`);
`Cargo.lock` files (workspace + eBPF crate) are committed and builds use `--locked`.

## Run

```sh
make run
```

## Run manually

Commands below were executed as written, from the repo root:

```sh
docker build -t ebpf-hello-rs .
docker run --rm --privileged --pid=host ebpf-hello-rs
```

Output (timestamps/pids vary):

```
[2026-12-12T03:41:33Z INFO  ebpf_hello] attached to syscalls:sys_enter_execve; waiting for execve (Ctrl-C to exit)
--- triggering execs: ls / ; uname -r ---
[2026-12-12T03:41:36Z INFO  ebpf_hello] Hello from eBPF: execve pid=16676 comm=entrypoint.sh
[2026-12-12T03:41:36Z INFO  ebpf_hello] Hello from eBPF: execve pid=16677 comm=entrypoint.sh
[2026-12-12T03:41:36Z INFO  ebpf_hello] Hello from eBPF: execve pid=16678 comm=entrypoint.sh
[2026-12-12T03:41:38Z INFO  ebpf_hello] exiting
```

Notes:
- `comm` is read at `sys_enter_execve`, i.e. *before* the exec, so it is the forking shell's name,
  not `ls`. The three events are `ls`, `uname` and `sleep` launched by the entrypoint script.
- pids are from the VM's root pid namespace (`--pid=host`), not container-local pids.
- `comm` is logged as the raw 16-byte buffer (a constant length is needed to pass the verifier with
  aya-log); the NUL padding is invisible in the terminal.
- The `docker build` already runs `cargo fmt --check` and `cargo clippy --locked -p ebpf-hello -- -D warnings`;
  the build fails if either complains.
