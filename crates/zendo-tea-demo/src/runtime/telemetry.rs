//! The telemetry of the demo: records as JSON lines in a file of the demo. A thread of its own
//! writes them, so a record never waits for the disk.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};

use serde_json::Value;
use std::thread;

#[derive(Clone)]
pub struct Telemetry {
    records: Option<Sender<Value>>,
}

impl Telemetry {
    pub fn open(path: PathBuf) -> Self {
        let (records, inbox) = mpsc::channel::<Value>();
        thread::spawn(move || {
            for record in inbox {
                // The telemetry is not data of the user: a failed line is lost, and the demo runs on.
                let line = format!("{record}\n");
                let _ = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                    .and_then(|mut f| f.write_all(line.as_bytes()));
            }
        });
        Self {
            records: Some(records),
        }
    }

    #[cfg(test)]
    pub fn off() -> Self {
        Self { records: None }
    }

    pub fn record(&self, record: Value) {
        if let Some(records) = &self.records {
            // The thread ends only with the process.
            let _ = records.send(record);
        }
    }
}
