use async_job_runner::errors::JobError;
use async_job_runner::job::Job;
use async_job_runner::runner::{Config, run_all};

#[tokio::test]
async fn concurrency_limit_caps_peak_and_scales_up() {
    let jobs_limited: Vec<Job> = (1..=6)
        .map(|id| Job::new(id, 20, 0, u64::from(id)))
        .collect();
    let cfg_limited = Config {
        max_concurrent: 2,
        attempt_timeout_ms: 200,
        max_retries: 0,
    };

    let (reports_limited, peak_limited) = run_all(jobs_limited, &cfg_limited).await;
    assert_eq!(reports_limited.len(), 6);
    assert!(peak_limited <= 2, "peak exceeded limit: {peak_limited}");
    assert!(
        peak_limited >= 2,
        "expected peak to reach 2, got {peak_limited}"
    );

    let jobs_wide: Vec<Job> = (1..=6)
        .map(|id| Job::new(id, 20, 0, u64::from(id)))
        .collect();
    let cfg_wide = Config {
        max_concurrent: 6,
        attempt_timeout_ms: 200,
        max_retries: 0,
    };

    let (reports_wide, peak_wide) = run_all(jobs_wide, &cfg_wide).await;
    assert_eq!(reports_wide.len(), 6);
    assert!(
        peak_wide > peak_limited,
        "expected peak_wide ({peak_wide}) > peak_limited ({peak_limited})"
    );
}

#[tokio::test]
async fn retries_succeed_when_budget_matches_and_fail_when_short() {
    let cfg_enough = Config {
        max_concurrent: 1,
        attempt_timeout_ms: 200,
        max_retries: 2,
    };
    let (reports_ok, _) = run_all(vec![Job::new(1, 5, 2, 21)], &cfg_enough).await;
    assert_eq!(reports_ok.len(), 1);
    assert_eq!(reports_ok[0].attempts(), 3);
    assert_eq!(*reports_ok[0].result(), Ok(42));

    let cfg_short = Config {
        max_concurrent: 1,
        attempt_timeout_ms: 200,
        max_retries: 1,
    };
    let (reports_err, _) = run_all(vec![Job::new(1, 5, 2, 21)], &cfg_short).await;
    assert_eq!(reports_err.len(), 1);
    assert_eq!(reports_err[0].attempts(), 2);
    assert!(
        matches!(reports_err[0].result(), Err(JobError::Transient(_))),
        "expected Err(Transient(_)), got {:?}",
        reports_err[0].result()
    );
}
