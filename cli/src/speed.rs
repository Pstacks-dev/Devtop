use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use std::time::{Duration, Instant};

const BASE_URL: &str = "https://speed.cloudflare.com";

pub async fn run(args: &[String]) -> Result<()> {
    let quick = args.iter().any(|arg| arg == "--quick");
    if args.iter().any(|arg| arg != "--quick") {
        return Err(anyhow!("Usage: devtop speed [--quick]"));
    }

    let (download_bytes, upload_bytes) = if quick {
        (1_000_000usize, 1_000_000usize)
    } else {
        (5_000_000usize, 2_000_000usize)
    };

    let client = Client::builder()
        .timeout(Duration::from_secs(35))
        .user_agent(concat!("DevTop/", env!("CARGO_PKG_VERSION")))
        .build()
        .context("Could not initialize the speed test client")?;

    println!("DevTop Internet Speed Test");
    println!("Server: Cloudflare speed test");
    println!(
        "Estimated data use: about {:.1} MB. Use --quick for a smaller test.",
        (download_bytes + upload_bytes) as f64 / 1_000_000.0
    );
    println!();

    let mut samples = Vec::with_capacity(5);
    for attempt in 1..=5 {
        let started = Instant::now();
        let response = client
            .get(format!("{BASE_URL}/__down?bytes=0&attempt={attempt}"))
            .header("cache-control", "no-cache")
            .send()
            .await
            .context("Latency test failed. Check your internet connection.")?
            .error_for_status()
            .context("Latency server returned an unsuccessful response")?;
        let _ = response.bytes().await?;
        samples.push(started.elapsed().as_secs_f64() * 1000.0);
    }

    let mut sorted = samples.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let latency = sorted[sorted.len() / 2];
    let jitter = if samples.len() > 1 {
        samples.windows(2).map(|pair| (pair[1] - pair[0]).abs()).sum::<f64>()
            / (samples.len() - 1) as f64
    } else {
        0.0
    };

    println!("Latency:  {latency:>8.1} ms (median)");
    println!("Jitter:   {jitter:>8.1} ms (average variation)");
    println!("Download: testing {download_bytes} bytes...");

    let started = Instant::now();
    let response = client
        .get(format!("{BASE_URL}/__down?bytes={download_bytes}"))
        .header("cache-control", "no-cache")
        .send()
        .await
        .context("Download test failed")?
        .error_for_status()
        .context("Download test returned an unsuccessful response")?;
    let body = response.bytes().await.context("Could not read download test data")?;
    let download_seconds = started.elapsed().as_secs_f64();
    if body.is_empty() || download_seconds <= 0.0 {
        return Err(anyhow!("Download test returned no data."));
    }
    let download_mbps = body.len() as f64 * 8.0 / download_seconds / 1_000_000.0;

    println!("Upload:   testing {upload_bytes} bytes...");
    let payload = vec![0u8; upload_bytes];
    let started = Instant::now();
    let response = client
        .post(format!("{BASE_URL}/__up"))
        .header("content-type", "application/octet-stream")
        .body(payload)
        .send()
        .await
        .context("Upload test failed")?
        .error_for_status()
        .context("Upload test returned an unsuccessful response")?;
    let _ = response.bytes().await?;
    let upload_seconds = started.elapsed().as_secs_f64();
    if upload_seconds <= 0.0 {
        return Err(anyhow!("Upload test could not measure elapsed time."));
    }
    let upload_mbps = upload_bytes as f64 * 8.0 / upload_seconds / 1_000_000.0;

    println!();
    println!("RESULTS");
    println!("  Ping:      {latency:>8.1} ms");
    println!("  Jitter:    {jitter:>8.1} ms");
    println!("  Download:  {download_mbps:>8.2} Mbps");
    println!("  Upload:    {upload_mbps:>8.2} Mbps");
    println!();
    println!("Speeds are estimates and can vary with Wi-Fi, server load, and other network activity.");
    Ok(())
}
