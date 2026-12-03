use crate::models::{ProcessedState, RawReading};
use redis::AsyncCommands;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::thread;
use std::time::Duration;
use tokio::sync::broadcast;

// CLASSIFICATION THRESHOLDS
const THRESH_FIDGET: f32 = 0.020; // Smoothed acceleration delta threshold for fidgeting
const THRESH_ACTIVE: f32 = 0.040; // Smoothed acceleration delta threshold for active
const SMOOTHING_WINDOW: usize = 10; // Number of samples for smoothing buffer

// ALERT CONFIGURATION
const ALERT_LIMIT_SEC: u64 = 1200; // 20 minutes

/// Classifies activity state based on PIR and smoothed acceleration
fn classify_state(pir: i32, smoothed_acc: f32) -> &'static str {
    if pir == 1 || smoothed_acc > THRESH_ACTIVE {
        "ACTIVE"
    } else if smoothed_acc > THRESH_FIDGET {
        "FIDGET"
    } else {
        "SEDENTARY"
    }
}

/// Turns raw sensor readings into classified states (smoothing + sedentary timer).
/// Used for both the real Arduino and the simulated sensor.
pub struct ReadingProcessor {
    acc_buffer: VecDeque<f32>,
    sedentary_timer: u64,
    last_second: Option<String>,
}

impl ReadingProcessor {
    pub fn new() -> Self {
        Self {
            acc_buffer: VecDeque::with_capacity(SMOOTHING_WINDOW),
            sedentary_timer: 0,
            last_second: None,
        }
    }

    pub fn process(&mut self, reading: RawReading) -> ProcessedState {
        // Add to smoothing buffer
        if self.acc_buffer.len() >= SMOOTHING_WINDOW {
            self.acc_buffer.pop_front();
        }
        self.acc_buffer.push_back(reading.acc);

        // Calculate smoothed acceleration (mean of buffer)
        let smoothed_acc: f32 = self.acc_buffer.iter().sum::<f32>() / self.acc_buffer.len() as f32;

        // Classify state
        let state = classify_state(reading.pir, smoothed_acc);

        // Update sedentary timer (once per second based on timestamp)
        if self.last_second.as_ref() != Some(&reading.ts) {
            self.last_second = Some(reading.ts.clone());

            match state {
                "ACTIVE" => self.sedentary_timer = 0,     // Reset on activity
                "FIDGET" => {}                            // Pause
                "SEDENTARY" => self.sedentary_timer += 1, // Increment
                _ => {}
            }
        }

        ProcessedState {
            state: state.to_string(),
            timer: self.sedentary_timer,
            val: smoothed_acc,
            alert: self.sedentary_timer >= ALERT_LIMIT_SEC,
            timestamp: reading.ts,
        }
    }
}

impl Default for ReadingProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// Simulated sensor for demos and cloud deployments without an Arduino.
/// Repeats a 90-second cycle: 30 s active, 20 s fidgeting, 40 s sitting still.
/// `tick` counts 100 ms samples (10 Hz, like the real sensor).
pub fn simulated_reading(tick: u64, ts: String) -> RawReading {
    let second_in_cycle = (tick / 10) % 90;
    // Small deterministic wobble so the graph is not a flat line
    let wobble = ((tick as f32) * 0.7).sin() * 0.004;
    let (pir, acc) = if second_in_cycle < 30 {
        (1, 0.060 + wobble)
    } else if second_in_cycle < 50 {
        (0, 0.030 + wobble)
    } else {
        (0, (0.006 + wobble).max(0.0))
    };
    RawReading { ts, pir, acc }
}

/// Sends one processed state to the WebSocket/DB channel and caches it in Redis.
fn publish(
    rt: &tokio::runtime::Runtime,
    tx: &broadcast::Sender<String>,
    redis_client: &redis::Client,
    output: &ProcessedState,
) {
    let json_out = serde_json::to_string(output).unwrap();
    rt.block_on(async {
        // Redis cache for reconnection
        if let Ok(mut con) = redis_client.get_multiplexed_async_connection().await {
            let _: () = con.lpush("sensor_history", &json_out).await.unwrap_or(());
            let _: () = con.ltrim("sensor_history", 0, 99).await.unwrap_or(());
        }
        // Push to WebSocket
        let _ = tx.send(json_out);
    });
}

pub fn spawn_serial_listener(tx: broadcast::Sender<String>, redis_client: redis::Client) {
    thread::spawn(move || {
        // Create a dedicated async runtime for the serial thread
        let rt = tokio::runtime::Runtime::new().unwrap();
        let mut processor = ReadingProcessor::new();

        // SENSOR_MODE=simulate: generate readings instead of reading the Arduino
        // (used by the automated cloud/demo deployment).
        let simulate = std::env::var("SENSOR_MODE")
            .map(|m| m.eq_ignore_ascii_case("simulate"))
            .unwrap_or(false);

        if simulate {
            println!("SENSOR_MODE=simulate: generating simulated sensor data at 10 Hz");
            let mut tick: u64 = 0;
            loop {
                let ts = chrono::Utc::now().format("%H:%M:%S").to_string();
                let output = processor.process(simulated_reading(tick, ts));
                publish(&rt, &tx, &redis_client, &output);
                tick = tick.wrapping_add(1);
                thread::sleep(Duration::from_millis(100));
            }
        }

        let port_name = std::env::var("SERIAL_PORT").unwrap_or_else(|_| "/dev/ttyACM0".to_string());
        let baud_rate = 115200;

        println!("Connecting to Arduino at {}...", port_name);

        let port = serialport::new(&port_name, baud_rate)
            .timeout(Duration::from_millis(1000))
            .open();

        match port {
            Ok(p) => {
                println!("Serial Connected! Processing raw sensor data...");
                let mut reader = BufReader::new(p);
                let mut line = String::new();

                loop {
                    line.clear();
                    if let Ok(bytes_read) = reader.read_line(&mut line) {
                        if bytes_read == 0 {
                            continue;
                        }

                        let clean_line = line.trim();
                        if clean_line.starts_with('{') {
                            // Parse raw Arduino data
                            if let Ok(reading) = serde_json::from_str::<RawReading>(clean_line) {
                                let output = processor.process(reading);
                                publish(&rt, &tx, &redis_client, &output);
                            }
                        }
                    }
                }
            }
            Err(e) => eprintln!("Serial Error: {}", e),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulator_produces_all_three_states() {
        let mut processor = ReadingProcessor::new();
        let mut seen = std::collections::HashSet::new();
        for tick in 0..900u64 {
            let ts = format!("00:{:02}:{:02}", tick / 600, (tick / 10) % 60);
            seen.insert(processor.process(simulated_reading(tick, ts)).state);
        }
        assert!(seen.contains("ACTIVE"));
        assert!(seen.contains("FIDGET"));
        assert!(seen.contains("SEDENTARY"));
    }

    #[test]
    fn sedentary_timer_counts_seconds_and_resets_on_activity() {
        let mut p = ReadingProcessor::new();
        for s in 0..5 {
            for _ in 0..10 {
                p.process(RawReading {
                    ts: format!("00:00:{:02}", s),
                    pir: 0,
                    acc: 0.0,
                });
            }
        }
        let still = p.process(RawReading {
            ts: "00:00:04".into(),
            pir: 0,
            acc: 0.0,
        });
        assert_eq!(still.state, "SEDENTARY");
        assert_eq!(still.timer, 5);
        let moved = p.process(RawReading {
            ts: "00:00:05".into(),
            pir: 1,
            acc: 0.0,
        });
        assert_eq!(moved.state, "ACTIVE");
        assert_eq!(moved.timer, 0);
    }
}
