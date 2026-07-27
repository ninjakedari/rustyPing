use crate::ping::PingResult;

pub struct LogEntry {
    pub timestamp: String,
    pub result: PingResult,
}

impl LogEntry {
    pub fn formatted(&self) -> String {
        let r = &self.result;
        let mut s = format!("{} Target: {}\n", self.timestamp, r.target);
        if let Some(ip) = &r.resolved_ip {
            s.push_str(&format!("Resolved IP: {}\nAverage", ip));
        }

        if r.success {
            s.push_str("Status: ✅ Reachable\n");
            if let Some(avg) = r.avg_latency {
                s.push_str(&format!("Average Latency: {:.1} ms\n", avg));
            }
            if let (Some(min), Some(max)) = (r.min_latency, r.max_latency) {
                s.push_str(&format!("Min/Max Latency: {:.1} / {:.1} ms\n", min, max));
            }
            if let Some(ttl) = r.ttl {
                s.push_str(&format!("TTL: {}\n", ttl));
            }
        } else {
            s.push_str("Status: ❌ Unreachable\n");
            if let Some(err) = &r.error_message {
                s.push_str(&format!("Error: {}\n", err));
            }
        }

        if let (Some(sent), Some(recv), Some(lost)) = (r.sent, r.received, r.lost) {
            s.push_str(&format!(
                "Packets: Sent={} Received={} Lost={} ({}% loss)\n",
                sent,
                recv,
                lost,
                if sent > 0 { lost * 100 / sent } else { 0 }
            ));
        }
        if !r.raw_output.trim().is_empty() {
            s.push_str(&format!("---\n{}\n---", r.raw_output.trim()));
        }

        s
    }
}

pub struct Logger {
    entries: Vec<LogEntry>,
}

impl Logger {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add(&mut self, timestamp: String, result: PingResult) {
        self.entries.push(LogEntry { timestamp, result });
    }
    pub fn entries(&self) -> &Vec<LogEntry> {
        &self.entries
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
