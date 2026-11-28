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
    let output = process::run_relaxed("ping.exe", &["-n", "4", "-w", "1000", host])?;

    // Локализация строк отличается, поэтому ищем числа вокруг латинских ключей
    // и fallback-им на последнее значение перед "ms".
    let average_ms = process::number_after(&output, "Average")
        .or_else(|| process::number_after(&output, "Среднее"))
        .or_else(|| process::number_before(&output, "ms"))
        .unwrap_or(0);
    let min_ms = process::number_after(&output, "Minimum").unwrap_or(average_ms);
    let max_ms = process::number_after(&output, "Maximum").unwrap_or(average_ms);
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
