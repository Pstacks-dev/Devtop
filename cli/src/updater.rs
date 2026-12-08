use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::{path::PathBuf, process::Stdio};
use tokio::{fs, process::Command};

const RELEASE_API: &str = "https://api.github.com/repos/Pstacks-dev/Devtop/releases/latest";
const USER_AGENT: &str = concat!("DevTop/", env!("CARGO_PKG_VERSION"));

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

fn version_tuple(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split('.').map(|part| {
        part.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)
    }).collect()
}
fn is_newer(latest: &str, current: &str) -> bool {
    let a=version_tuple(latest); let b=version_tuple(current);
    for i in 0..a.len().max(b.len()) {
        let x=*a.get(i).unwrap_or(&0); let y=*b.get(i).unwrap_or(&0);
        if x != y { return x > y; }
    }
    false
}
fn asset_name() -> Result<&'static str> {
    #[cfg(target_os = "windows")] { return Ok("DevTop-Setup.exe"); }
    #[cfg(target_os = "macos")] { return Ok("DevTop-macos-universal.dmg"); }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))] { return Ok("DevTop-linux-x86_64.AppImage"); }
    #[allow(unreachable_code)]
    Err(anyhow!("Automatic updates are not packaged for this operating system/architecture yet."))
}

pub async fn update() -> Result<()> {
    let client = reqwest::Client::builder().user_agent(USER_AGENT).build()?;
    println!("Checking GitHub Releases...");
    let release: Release = client.get(RELEASE_API).send().await
        .context("Could not reach GitHub Releases")?.error_for_status()?.json().await
        .context("GitHub returned an invalid latest-release response")?;
    let latest = release.tag_name.trim_start_matches('v');
    let current = env!("CARGO_PKG_VERSION");
    println!("Installed: {current}\nLatest:    {latest}");
    if !is_newer(latest, current) {
        println!("DevTop is already up to date. Release: {}", release.html_url);
        return Ok(());
    }
    let name = asset_name()?;
    let asset = release.assets.iter().find(|a| a.name == name)
        .ok_or_else(|| anyhow!("Release {} does not contain {name} yet. Try again after the release workflow finishes.", release.tag_name))?;
    println!("Downloading {name}...");
    let response = client.get(&asset.browser_download_url).send().await?.error_for_status()?;
    let bytes = response.bytes().await?;
    if bytes.is_empty() { return Err(anyhow!("GitHub returned an empty installer.")); }

    #[cfg(target_os = "windows")]
    {
        let temp = std::env::temp_dir().join(format!("DevTop-Update-{latest}.exe"));
        fs::write(&temp, &bytes).await?;
        println!("Launching the DevTop installer. It will update the existing per-user installation.");
        Command::new(&temp)
            .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
            .spawn().context("Downloaded installer, but could not launch it")?;
        println!("Installer launched. Allow it to finish before opening DevTop again.");
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        let appimage = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("Could not locate the AppImage that launched DevTop. Run the AppImage directly, then retry 'devtop update'."))?;
        let parent = appimage.parent().ok_or_else(|| anyhow!("Cannot locate AppImage directory"))?;
        let file_name = appimage.file_name().ok_or_else(|| anyhow!("Invalid AppImage path"))?;
        let temp = parent.join(format!("{}.new", file_name.to_string_lossy()));
        let backup = parent.join(format!("{}.old", file_name.to_string_lossy()));
        fs::write(&temp, &bytes).await?;
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o755)).await?;
        if backup.exists() { fs::remove_file(&backup).await?; }
        fs::rename(&appimage, &backup).await.context("Cannot replace AppImage; check directory permissions")?;
        if let Err(e) = fs::rename(&temp, &appimage).await {
            let _ = fs::rename(&backup, &appimage).await;
            return Err(e).context("Could not install updated AppImage; previous version restored");
        }
        let _ = fs::remove_file(backup).await;
        println!("Updated AppImage successfully. Restart DevTop to use version {latest}.");
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        let temp = std::env::temp_dir().join(format!("DevTop-{latest}.dmg"));
        fs::write(&temp, &bytes).await?;
        Command::new("open").arg(&temp).stdin(Stdio::null()).spawn()
            .context("Downloaded the update, but could not open the disk image")?;
        println!("The update disk image is open. Run DevTop-Installer.pkg inside it to replace the installed version.");
        return Ok(());
    }
}
