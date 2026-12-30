use std::time::Duration;

use tokio::time::sleep;

use crate::errors::JobError;

pub struct Job {
    id: u32,
    latency_ms: u64,
    fail_first: u32,
    payload: u64,
}

impl Job {
    pub fn new(id: u32, latency_ms: u64, fail_first: u32, payload: u64) -> Job {
        Job {
            id,
            latency_ms,
            fail_first,
            payload,
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn latency(&self) -> u64 {
        self.latency_ms
    }

    pub fn fails(&self) -> u32 {
        self.fail_first
    }

    pub fn payload(&self) -> u64 {
        self.payload
    }
}

pub async fn execute(job: &Job, attempt: u32) -> Result<u64, JobError> {
    sleep(Duration::from_millis(job.latency_ms)).await;
    if attempt <= job.fail_first {
        Err(JobError::Transient(format!(
            "job {} failed on attempt {attempt}",
            job.id
        )))
    } else {
        Ok(job.payload * 2)
    }
}
