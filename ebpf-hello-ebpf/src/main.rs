#![no_std]
#![no_main]

use aya_ebpf::{
    helpers::{bpf_get_current_comm, bpf_get_current_pid_tgid},
    macros::tracepoint,
    programs::TracePointContext,
};
use aya_log_ebpf::info;

#[tracepoint]
pub fn ebpf_hello(ctx: TracePointContext) -> u32 {
    match try_ebpf_hello(&ctx) {
        Ok(ret) => ret,
        Err(ret) => ret,
    }
}

fn try_ebpf_hello(ctx: &TracePointContext) -> Result<u32, u32> {
    let pid = (bpf_get_current_pid_tgid() >> 32) as u32;
    let comm = bpf_get_current_comm().map_err(|_| 1u32)?;
    // comm is a fixed 16-byte, NUL-padded buffer; log it whole (constant length
    // keeps the verifier happy). The NUL padding is not printable.
    // SAFETY: only used for display; aya-log copies the bytes verbatim.
    let name = unsafe { core::str::from_utf8_unchecked(&comm) };
    info!(ctx, "Hello from eBPF: execve pid={} comm={}", pid, name);
    Ok(0)
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
