use anyhow::{anyhow, Context, Result};
use std::fs::File;
use std::io::copy;
use std::path::PathBuf;
use std::process::{Command, Child, Stdio};
use tempfile::TempDir;
use flate2::read::GzDecoder;
use tar::Archive;
use tokio::net::TcpListener;

/// Manages the geckodriver subprocess and its temporary directory.
pub struct GeckodriverHandle {
    child: Child,
    port: u16,
    // The temp_dir must be kept for the lifetime of the handle to prevent
    // its premature deletion.
    _temp_dir: TempDir,
}

impl GeckodriverHandle {
    /// Returns the port that geckodriver is running on
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for GeckodriverHandle {
    /// Kills the geckodriver process upon dropping the handle.
    fn drop(&mut self) {
        println!("Shutting down geckodriver on port {}...", self.port);
        if let Err(e) = self.child.kill() {
            eprintln!("Failed to kill geckodriver process: {}", e);
        }
        if let Err(e) = self.child.wait() {
            eprintln!("Failed to wait for geckodriver process to exit: {}", e);
        }
        println!("Geckodriver on port {} shut down successfully.", self.port);
    }
}

/// Downloads and extracts the geckodriver binary.
///
/// # Returns
///
/// A `Result` containing the path to the geckodriver binary and the temporary directory
/// that must be kept alive for the binary to remain accessible.
pub async fn download_geckodriver() -> Result<(PathBuf, TempDir)> {
    println!("Downloading geckodriver...");

    // 1. Create a temporary directory to store the download and binary.
    let temp_dir = tempfile::tempdir().context("Failed to create temporary directory")?;
    println!("Created temp directory: {:?}", temp_dir.path());

    // 2. Define the download URL for geckodriver.
    let url = "https://github.com/mozilla/geckodriver/releases/download/v0.36.0/geckodriver-v0.36.0-linux64.tar.gz";

    // 3. Download the geckodriver .tar.gz file.
    println!("Downloading geckodriver from: {}", url);
    let response = reqwest::get(url).await.context("Failed to start download")?;
    if !response.status().is_success() {
        return Err(anyhow!("Failed to download geckodriver: HTTP status {}", response.status()));
    }
    let content = response.bytes().await.context("Failed to read download content")?;

    // 4. Decompress and extract the archive.
    println!("Extracting geckodriver archive...");
    let tar_gz_reader = std::io::Cursor::new(content);
    let tar = GzDecoder::new(tar_gz_reader);
    let mut archive = Archive::new(tar);
    archive.unpack(temp_dir.path()).context("Failed to extract .tar.gz archive")?;
    println!("Extraction completed.");

    // 5. Locate the geckodriver binary within the temp directory.
    let geckodriver_path = temp_dir.path().join("geckodriver");
    if !geckodriver_path.exists() {
        return Err(anyhow!("Geckodriver binary not found after extraction at {:?}", geckodriver_path));
    }

    // 6. Make the binary executable (for Unix-like systems).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        println!("Setting executable permissions for geckodriver...");
        let mut perms = std::fs::metadata(&geckodriver_path)?.permissions();
        perms.set_mode(0o755); // rwxr-xr-x
        std::fs::set_permissions(&geckodriver_path, perms)
            .context("Failed to set executable permissions")?;
    }

    Ok((geckodriver_path, temp_dir))
}

/// Starts a geckodriver instance on an available port.
///
/// # Returns
///
/// A `Result` containing a `GeckodriverHandle` on success.
pub async fn start_geckodriver_instance(geckodriver_path: &PathBuf) -> Result<GeckodriverHandle> {
    // Find an available port
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    drop(listener);

    println!("Launching geckodriver on port {}...", port);
    let child = Command::new(geckodriver_path)
        .arg("--port")
        .arg(port.to_string())
        // Redirect stdout and stderr to null to prevent browser logs
        // from cluttering the application's output.
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to spawn geckodriver process")?;

    println!("Geckodriver launched successfully on port {} (PID: {}).", port, child.id());

    // Create a new temp dir that will be kept for the lifetime of this handle
    // We need to create a new one since the original is owned by the caller
    let temp_dir = tempfile::tempdir().context("Failed to create temporary directory")?;

    Ok(GeckodriverHandle {
        child,
        port,
        _temp_dir: temp_dir,
    })
}