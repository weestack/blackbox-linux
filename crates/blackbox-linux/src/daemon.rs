use std::{
    fmt::format,
    fs::{Permissions, remove_file},
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    time::Duration,
};

use anyhow::Result;
use chrono::{DateTime, Utc};
use log::{debug, info, warn};
use tokio::{
    fs::set_permissions,
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter},
    net::{UnixListener, UnixStream, unix::SocketAddr},
    sync::Notify,
    time::{sleep, timeout},
};

use crate::{SOCKET_FILE_MODE, SOCKET_PATH};
pub struct Daemon {
    started: DateTime<Utc>,
    shutdown: Notify,
}

impl Daemon {
    pub fn new() -> Self {
        Self {
            started: Utc::now(),
            shutdown: Notify::new(),
        }
    }
    pub async fn run(mut self) -> Result<u8> {
        // TODO use logger
        // TODO use env

        let path = PathBuf::from(SOCKET_PATH);
        let sleep_timer = Duration::from_millis(50);
        if path.exists() {
            // TODO check if already running, if so abort boot and throw error
            remove_file(&path)?;
        }

        let listener = UnixListener::bind(&path)?;
        set_permissions(&path, Permissions::from_mode(SOCKET_FILE_MODE)).await?;
        info!("Started {} and ready to communicate", SOCKET_PATH);

        loop {
            tokio::select! {
                _ = self.shutdown.notified() => {
                    info!("Shutting down socket communication plane");
                    break
                }
                accept = listener.accept() => {
                    match accept {
                        Ok((stream, addr)) => {
                            info!("{:?} {:?}", stream, addr);
                            tokio::spawn( Self::handle_connection(stream, addr));
                        }
                        _ => {}
                    }
                }
            }
            sleep(sleep_timer).await;
        }

        Ok(0)
    }

    async fn handle_connection(stream: UnixStream, _addr: SocketAddr) {
        let (read, write) = stream.into_split();
        let mut reader = BufReader::new(read);
        let mut writer = BufWriter::new(write);
        let mut msg = String::new();
        info!("starting client");

        loop {
            // Note the timeout is from a personal perspective, I would not expect a human to prompt commands into the unix socket
            // That would most likely happen from an integration or cli tool, which operates at microseconds, not seconds.
            let next_stat = timeout(Duration::from_secs(5), reader.read_line(&mut msg)).await;
            match next_stat {
                // other end hung up
                Ok(Ok(0)) => {
                    debug!("The other end hung up, closing tcp connection...");
                    return;
                }
                // timeout reached, we dont have time for this, just hang up
                Ok(Err(e)) => warn!("some network error? {e}"),

                Err(_) => {
                    let _ = writer
                        .write_all("No message received in 5 second, closing connection".as_bytes())
                        .await;
                    let _ = writer.write_all(b"\n").await;
                    writer.flush().await.unwrap();
                    let _ = writer.shutdown().await;
                    return;
                }

                _ => {
                    info!("doing nothing with what I got?, {next_stat:?}")
                }
            }

            match msg.as_str() {
                "ping" => {
                    let _ = writer.write_all("PONG".as_bytes()).await;
                    let _ = writer.write_all(b"\n").await;
                }
                _ => {
                    let fmt = format!("arg {} unknown, try using help to list the commands", msg);
                    let _ = writer.write_all(fmt.as_bytes()).await;
                    let _ = writer.write_all(b"\n").await;
                }
            };
            msg.clear();
        }
    }


    
}
