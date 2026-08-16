pub mod daemon;
mod kernel_check;
// TODO: Add security for the socket communication

// TODO move to default env file
pub const SOCKET_PATH: &str = "/run/blackbox-linux.sock";
// TODO move to default env file
pub const TCP_BIND: &str = "127.0.0.1";

/// Only allow creator/root to interact with the socket
pub const SOCKET_FILE_MODE: u32 = 0o600;
