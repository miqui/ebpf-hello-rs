use aya::{include_bytes_aligned, programs::TracePoint, Ebpf};
use aya_log::EbpfLogger;
use ebpf_hello_common::{TP_CATEGORY, TP_NAME};
use log::{info, warn};
use tokio::signal;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    // Older kernels account BPF memory against RLIMIT_MEMLOCK.
    let rlim = libc::rlimit {
        rlim_cur: libc::RLIM_INFINITY,
        rlim_max: libc::RLIM_INFINITY,
    };
    // SAFETY: plain syscall wrapper with a valid pointer.
    let ret = unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &rlim) };
    if ret != 0 {
        warn!("remove limit on locked memory failed, ret is: {ret}");
    }

    let mut ebpf = Ebpf::load(include_bytes_aligned!(concat!(
        env!("OUT_DIR"),
        "/ebpf-hello.bpf"
    )))?;
    if let Err(e) = EbpfLogger::init(&mut ebpf) {
        warn!("failed to initialize eBPF logger: {e}");
    }

    let program: &mut TracePoint = ebpf.program_mut("ebpf_hello").unwrap().try_into()?;
    program.load()?;
    program.attach(TP_CATEGORY, TP_NAME)?;
    info!("attached to {TP_CATEGORY}:{TP_NAME}; waiting for execve (Ctrl-C to exit)");

    signal::ctrl_c().await?;
    info!("exiting");
    Ok(())
}
