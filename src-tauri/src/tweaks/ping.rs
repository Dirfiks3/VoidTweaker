use crate::{error::AppResult, tweaks::process};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingResult {
    pub host: String,
    pub average_ms: u32,
    pub min_ms: u32,
    pub max_ms: u32,
    pub loss_percent: u32,
}

pub fn measure(host: &str) -> AppResult<PingResult> {
    #[cfg(windows)]
    let output = process::run_relaxed("ping.exe", &["-n", "4", "-w", "1000", host])?;
    #[cfg(not(windows))]
    let output = process::run_relaxed("ping", &["-c", "4", "-W", "1", host])?;

    let average_ms = process::number_after(&output, "Average")
        .or_else(|| process::number_after(&output, "Среднее"))
        .or_else(|| parse_linux_avg(&output))
        .or_else(|| process::number_before(&output, "ms"))
        .unwrap_or(0);
    let min_ms = process::number_after(&output, "Minimum")
        .or_else(|| parse_linux_minmaxavg(&output).map(|v| v.0))
        .unwrap_or(average_ms);
    let max_ms = process::number_after(&output, "Maximum")
        .or_else(|| parse_linux_minmaxavg(&output).map(|v| v.1))
        .unwrap_or(average_ms);
    let loss_percent = output
        .split(['%', '(', ')'])
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .filter(|value| *value <= 100)
        .last()
        .unwrap_or(0);

    Ok(PingResult {
        host: host.to_string(),
        average_ms,
        min_ms,
        max_ms,
        loss_percent,
    })
}

#[cfg(not(windows))]
fn parse_linux_avg(output: &str) -> Option<u32> {
    // rtt min/avg/max/mdev = 10.123/20.456/30.789/1.234 ms
    let line = output.lines().find(|l| l.contains("min/avg/max"))?;
    let nums = line.split('=').nth(1)?;
    let avg = nums.split('/').nth(1)?.trim();
    let avg = avg.split_whitespace().next().unwrap_or(avg);
    avg.parse::<f32>().ok().map(|v| v.round() as u32)
}

#[cfg(not(windows))]
fn parse_linux_minmaxavg(output: &str) -> Option<(u32, u32)> {
    let line = output.lines().find(|l| l.contains("min/avg/max"))?;
    let nums = line.split('=').nth(1)?;
    let mut parts = nums.split('/');
    let min = parts.next()?.trim().parse::<f32>().ok()? as u32;
    let _avg = parts.next()?;
    let max = parts.next()?.trim().parse::<f32>().ok()? as u32;
    Some((min, max))
}
