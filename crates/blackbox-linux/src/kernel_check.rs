/// Each bpf program registered, that will run, will have its own minimal settings to run list
/// For each program, all the minimums will be merged and then finally checked against the running kernel
/// At preflight before starting the service, or try to give a descriptive error
/// Docs: https://github.com/iovisor/bcc/blob/master/docs/kernel_config.md
/// TODO: Preflight check
/// TODO: Custom error message for each parameter and the responsibility for that
use anyhow::{Result, bail};
use nix::sys::utsname::uname;
use std::env::consts::{ARCH, OS};

// TODO: add double checking, both /boot/config-$(uname -r) and where possible in the active system e.g /proc/sys/kernel and /sys/kernel/...
// Better to use more time to check through than to disapoint people down the line
#[repr(C)]
enum KernelParameters {
    /// Bpf subsystem
    CONFIG_BPF_SYSCALL(bool),
    CONFIG_BPF_JIT(bool),
    CONFIG_BPF_JIT_ALWAYS_ON(bool),
    CONFIG_BPF_JIT_DEFAULT_ON(bool),
    CONFIG_BPF_UNPRIV_DEFAULT_OFF(bool),

    /// LSM
    CONFIG_BPF_LSM(bool),
    CONFIG_LSM(&'static str),

    /// Systemd
    CONFIG_CGROUP_BPF(bool),

    /// NET
    CONFIG_IPV6_SEG6_BPF(bool),
    CONFIG_NETFILTER_BPF_LINK(bool),
    CONFIG_NETFILTER_XT_MATCH_BPF(&'static str),
    CONFIG_NET_CLS_BPF(&'static str),
    CONFIG_NET_ACT_BPF(&'static str),
    CONFIG_BPF_STREAM_PARSER(bool),
    CONFIG_LWTUNNEL_BPF(bool),

    /// Hardware
    CONFIG_HID_BPF(bool),

    /// Kprobe, Uprobe, Perf events -- eg dynamic events
    CONFIG_BPF_EVENTS(bool),
}

enum Architecture {
    X86_64,
    Aarch64,
}

impl Architecture {
    /// only intended to be used with std::env:consts::ARCH
    fn from_str(arch: &str) -> Result<Architecture, anyhow::Error> {
        match arch {
            "x86_64" => Ok(Architecture::X86_64),
            "aarch64" => Ok(Architecture::Aarch64),
            _ => bail!("Unsupported architecture {arch}"),
        }
    }
}

struct KernelState {
    loaded_parameters: Vec<String>,
    architecture: Architecture,
    kernel_version: String,
}

impl KernelState {
    // TODO: Load current kernel version
    // TODO: Load current architecture
    // TODO: Load kernel feature parameters to check for bpf support

    fn load_state() -> Result<()> {
        if OS != "linux" {
            bail!(
                "Current {OS} operating system is not support, Blackbox linux is only intended to run on Linux"
            )
        }

        // Throw an error already here if not supported aarch
        let architecture: Architecture = Architecture::from_str(ARCH)?;

        // TODO: Evalute if we can tell early that this kernel wont work, proably all below 5.12 x86_64 and all below 6.8 on Aarch64
        let release = uname()?;
        println!("{:#?}", release);
        let kernel_config = std::fs::read_to_string(format!(
            "/boot/config-{}",
            release.release().to_string_lossy()
        ))?;

        Ok(())
    }
}
