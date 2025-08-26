use anyhow::{anyhow, Context, Result};
use std::fs::File;
use std::io::copy;
use std::path::PathBuf;
use std::process::{Command, Child, Stdio};
use tempfile::TempDir;
use flate2::read::GzDecoder;
use tar::Archive;

/// Manages the geckodriver subprocess and its temporary directory.
///
/// When this struct is dropped, it will automatically kill the geckodriver
/// process and delete the temporary directory, ensuring proper cleanup.
pub struct GeckodriverHandle {
    child: Child,
    // The temp_dir must be kept for the lifetime of the handle to prevent
    // its premature deletion.
    _temp_dir: TempDir,
}

impl Drop for GeckodriverHandle {
    /// Kills the geckodriver process upon dropping the handle.
    fn drop(&mut self) {
        println!("Shutting down geckodriver...");
        if let Err(e) = self.child.kill() {
            eprintln!("Failed to kill geckodriver process: {}", e);
        }
        if let Err(e) = self.child.wait() {
            eprintln!("Failed to wait for geckodriver process to exit: {}", e);
        }
        println!("Geckodriver shut down successfully.");
    }
}

/// Downloads, extracts, and starts the geckodriver binary.
///
/// # Returns
///
/// A `Result` containing a `GeckodriverHandle` on success. The handle ensures
/// that when it goes out of scope, the geckodriver process is terminated and
/// all temporary files are cleaned up.
pub async fn start_geckodriver() -> Result<GeckodriverHandle> {
    println!("Starting geckodriver setup...");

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

    // 7. Start the geckodriver process on port 4444.
    println!("Launching geckodriver on port 4444...");
    let child = Command::new(&geckodriver_path)
        .arg("--port")
        .arg("4444")
        // Redirect stdout and stderr to null to prevent browser logs
        // from cluttering the application's output.
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to spawn geckodriver process")?;

    println!("Geckodriver launched successfully (PID: {}).", child.id());

    Ok(GeckodriverHandle {
        child,
        _temp_dir: temp_dir,
    })
}
