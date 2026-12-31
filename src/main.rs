use std::process::ExitCode;

use async_job_runner::job::Job;
use async_job_runner::runner::{Config, run_all};
use async_job_runner::stats::{
    avg_success_elapsed_ms, failure_count, slowest_job, success_count, total_attempts,
};

#[tokio::main]
async fn main() -> ExitCode {
    let cfg = Config {
        max_concurrent: 3,
        attempt_timeout_ms: 100,
        max_retries: 2,
    };

    let jobs = vec![
        Job::new(1, 20, 0, 10),  // succeeds on attempt 1
        Job::new(2, 35, 2, 20),  // fail_first: 2 -> succeeds on attempt 3
        Job::new(3, 50, 1, 30),  // succeeds on attempt 2
        Job::new(4, 150, 0, 40), // latency_ms > 100ms timeout -> fails with Timeout
        Job::new(5, 25, 2, 50),  // fail_first: 2 -> succeeds on attempt 3
        Job::new(6, 40, 3, 60),  // fail_first: 3 > max_retries (2) -> fails with Transient
        Job::new(7, 15, 0, 70),  // succeeds on attempt 1
        Job::new(8, 60, 1, 80),  // succeeds on attempt 2
        Job::new(9, 30, 0, 90),  // succeeds on attempt 1
        Job::new(10, 45, 0, 100),
    ];

    let (reports, peak) = run_all(jobs, &cfg).await;

    for report in &reports {
        match report.result() {
            Ok(val) => println!(
                "job {:>2}: Ok({val}) in {} attempt(s) ({} ms)",
                report.id(),
                report.attempts(),
                report.elapsed_ms()
            ),
            Err(err) => println!(
                "job {:>2}: Err({err}) in {} attempt(s) ({} ms)",
                report.id(),
                report.attempts(),
                report.elapsed_ms()
            ),
        }
    }

    let ok_count = success_count(&reports);
    let err_count = failure_count(&reports);
    let attempts = total_attempts(&reports);

    println!("\nSummary: {ok_count} succeeded, {err_count} failed, {attempts} total attempts");

    match avg_success_elapsed_ms(&reports) {
        Some(avg) => println!("Average elapsed (successful): {avg:.1} ms"),
        None => println!("Average elapsed (successful): n/a"),
    }

    if let Some(slowest) = slowest_job(&reports) {
        println!(
            "slowest job: id {} ({} ms)",
            slowest.id(),
            slowest.elapsed_ms()
        );
    }

    println!("Peak concurrency: {peak} (limit: {})", cfg.max_concurrent);

    if err_count > 0 {
        eprintln!("run finished with {err_count} failed job(s)");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
