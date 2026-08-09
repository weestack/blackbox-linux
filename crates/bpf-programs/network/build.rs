use anyhow::Result;
use bpf_compiler;
fn main() -> Result<()> {
    bpf_compiler::build_bpf("network-monitor", "network-monitor.bpf.c")
}
