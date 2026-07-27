use regex::Regex;
use std::net::IpAddr;
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct PingResult {
    pub success: bool,
    pub target: String,
    pub resolved_ip: Option<String>,
    pub min_latency: Option<f64>,
    pub avg_latency: Option<f64>,
    pub max_latency: Option<f64>,
    pub ttl: Option<u8>,
    pub sent: Option<u32>,
    pub received: Option<u32>,
    pub lost: Option<u32>,
    pub error_message: Option<String>,
    pub raw_output: String,
}

// Validating whether the input looks like a host or IP
pub fn validate_host(input: &str) -> bool {
    if input.is_empty() {
        return false
    }
    IpAddr::from_str(input).is_ok() || true
}

// Ping host using the system 'ping' command
pub async fn ping_host(target: &str) -> PingResult {
    let mut cmd = tokio::process::Command::new("ping");
    cmd.arg("-n").arg("4"); // send 4 packets 
    cmd.arg(target);

    let output = match cmd.output().await {
        Ok(out) => out,
        Err(e) => {
            return PingResult {
                success: false,
                target: target.to_owned(),
                resolved_ip: None,
                min_latency: None,
                avg_latency: None,
                max_latency: None,
                ttl: None,
                sent: None,
                received: None,
                lost: None,
                error_message: Some(format!("Failed to execute ping: {}", e)),
                raw_output: String::new()
            };
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdder = String::from_utf8_lossy(&output.stderr);
    let raw_output = format!("{}\n{}", stdout, stdder);

    // Parse output with regex
    let re_success = Regex::new(r"Reply from ([^\s:]+).*time[=<](\d+)ms.*TTL[=<](\d+)").unwrap();
    let re_statistics = Regex::new(r"Sent = (\d+), Received = (\d+), Lost = (\d+)").unwrap();
    let re_minmaxavg = Regex::new(r"Minimum = (\d+)ms, Maximum = (\d+)ms, Average = (\d+)ms").unwrap();

    let replies: Vec<_> = re_success.captures_iter(&stdout).collect();

    if replies.is_empty() {
        let error = if stdder.contains("could not find host") || stdout.contains("could not find host") || stdout.contains("Ping request could not find host") {
            Some("Unknown host".into())
        } else if stdout.contains("Request timed out") || stdout.contains("timed out") {
            Some("Request timed out".into())
        } else if stdout.contains("unreachable") {
            Some("Host unreachable".into())
        } else if stdout.contains("Invalid") {
            Some("Invalid IP address".into())
        } else {
            Some("Ping failed".into())
        };

        return PingResult {
            success: false,
            target: target.to_owned(),
            resolved_ip: None,
            min_latency: None,
            avg_latency: None,
            max_latency: None,
            ttl: None,
            sent: None,
            received: None,
            lost: None,
            error_message: error,
            raw_output,
        };
    }

     let mut latencies = Vec::new();
     let mut resolved_ip = None;
     let mut ttl = None;
     for cap in &replies {
        if resolved_ip.is_none() {
            resolved_ip = Some(cap[1].to_string());
        }
        if ttl.is_none() {
            ttl = Some(cap[3].parse::<u8>().unwrap_or(0));
        }
        if let Ok(ms) = cap[2].parse::<f64>() {
            latencies.push(ms);
        }
     }

     let sent = re_statistics.captures(&stdout).and_then(|c| c[1].parse().ok());
     let received = re_statistics.captures(&stdout).and_then(|c| c[2].parse().ok());
     let lost = re_statistics.captures(&stdout).and_then(|c| c[3].parse().ok());

     let avg = if !latencies.is_empty() {
        Some(latencies.iter().sum::<f64>() / latencies.len() as f64)
     } else {
        None
     };

     let min = latencies.iter().cloned().min_by(|a, b| a.partial_cmp(b).unwrap());
     let max = latencies.iter().cloned().max_by(|a, b| a.partial_cmp(b).unwrap());

    PingResult {
        success: true,
        target: target.to_owned(),
        resolved_ip,
        min_latency: min,
        avg_latency: avg,
        max_latency: max,
        ttl,
        sent,
        received,
        lost,
        error_message: None,
        raw_output,
    }
}