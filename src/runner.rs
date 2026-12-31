use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::Semaphore;

use crate::errors::JobError;
use crate::job::{Job, execute};

pub struct Config {
    pub max_concurrent: usize,
    pub attempt_timeout_ms: u64,
    pub max_retries: u32,
}

pub struct JobReport {
    id: u32,
    attempts: u32,
    result: Result<u64, JobError>,
    elapsed_ms: u64,
}

impl JobReport {
    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    pub fn result(&self) -> &Result<u64, JobError> {
        &self.result
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed_ms
    }
}

pub async fn run_all(jobs: Vec<Job>, cfg: &Config) -> (Vec<JobReport>, usize) {
    // copy config values and create shared synchronized state
    let (max_concurrent, attempt_timeout_ms, max_retries) =
        (cfg.max_concurrent, cfg.attempt_timeout_ms, cfg.max_retries);
    let sem = Arc::new(Semaphore::new(max_concurrent));
    let arc_mux = Arc::new(Mutex::new((0usize, 0usize)));
    let mut task_handles = Vec::new();

    // spawn one task per job
    for job in jobs {
        let job_id = job.id();
        let sem = Arc::clone(&sem);
        let arc_mux = Arc::clone(&arc_mux);

        let handle = tokio::spawn(async move {
            // acquire an owned semaphore permit
            let _permit = match sem.acquire_owned().await {
                Ok(permit) => permit,
                Err(_) => {
                    return JobReport {
                        id: job_id,
                        attempts: 0,
                        result: Err(JobError::Join(String::from("semaphore closed"))),
                        elapsed_ms: 0,
                    };
                }
            };

            // record start time and update (current, peak) without crossing .await
            let start = Instant::now();
            {
                if let Ok(mut guard) = arc_mux.lock() {
                    guard.0 += 1;
                    if guard.0 > guard.1 {
                        guard.1 = guard.0;
                    }
                }
            }

            // run attempts in a loop that breaks with (attempt, result)
            let mut attempt: u32 = 1;
            let (attempts, result) = loop {
                let outcome = tokio::time::timeout(
                    Duration::from_millis(attempt_timeout_ms),
                    execute(&job, attempt),
                )
                .await;

                let attempt_result = match outcome {
                    Ok(res) => res,
                    Err(_) => Err(JobError::Timeout {
                        job: job_id,
                        ms: attempt_timeout_ms,
                    }),
                };

                match attempt_result {
                    Ok(value) => break (attempt, Ok(value)),
                    Err(_) if attempt <= max_retries => {
                        attempt += 1;
                    }
                    Err(err) => break (attempt, Err(err)),
                }
            };

            {
                if let Ok(mut guard) = arc_mux.lock() {
                    guard.0 -= 1;
                }
            }

            let elapsed_ms = start.elapsed().as_millis() as u64;
            drop(_permit);

            JobReport {
                id: job_id,
                attempts,
                result,
                elapsed_ms,
            }
        });

        task_handles.push((job_id, handle));
    }

    let mut reports = Vec::with_capacity(task_handles.len());
    for (job_id, handle) in task_handles {
        match handle.await {
            Ok(report) => reports.push(report),
            Err(join_err) => reports.push(JobReport {
                id: job_id,
                attempts: 0,
                result: Err(join_err.into()),
                elapsed_ms: 0,
            }),
        }
    }

    reports.sort_by_key(|report| report.id());
    let peak = match arc_mux.lock() {
        Ok(guard) => guard.1,
        Err(poisoned) => poisoned.into_inner().1,
    };

    (reports, peak)
}

#[cfg(test)]
impl JobReport {
    pub(crate) fn new_for_test(
        id: u32,
        attempts: u32,
        result: Result<u64, JobError>,
        elapsed_ms: u64,
    ) -> Self {
        Self {
            id,
            attempts,
            result,
            elapsed_ms,
        }
    }
}
