use crate::runner::JobReport;

/// Couts how many reports completed with 'Ok(_)'.
///
/// # Examples
///
/// ''''
///  use job_runner::stats::success_count;
///
/// assert_eq!(success_count(&[]), 0);
/// ```
pub fn success_count(reports: &[JobReport]) -> usize {
    reports.iter().filter(|r| r.result().is_ok()).count()
}

pub fn failure_count(reports: &[JobReport]) -> usize {
    reports.iter().filter(|r| r.result().is_err()).count()
}

pub fn total_attempts(reports: &[JobReport]) -> u32 {
    reports.iter().map(|r| r.attempts()).sum()
}

pub fn slowest_job(reports: &[JobReport]) -> Option<&JobReport> {
    reports.iter().max_by_key(|r| r.elapsed_ms())
}

pub fn avg_success_elapsed_ms(reports: &[JobReport]) -> Option<f64> {
    let (sum, count) = reports
        .iter()
        .filter(|r| r.result().is_ok())
        .fold((0_u128, 0_usize), |(sum, count), r| {
            (sum + u128::from(r.elapsed_ms()), count + 1)
        });

    if count == 0 {
        None
    } else {
        Some(sum as f64 / count as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::JobError;

    #[test]
    fn stats_functions_match_hand_built_reports() {
        let reports = vec![
            JobReport::new_for_test(1, 1, Ok(20), 10),
            JobReport::new_for_test(2, 3, Ok(40), 25),
            JobReport::new_for_test(3, 2, Ok(60), 40),
            JobReport::new_for_test(
                4,
                3,
                Err(JobError::Transient(String::from("temp error"))),
                90,
            ),
        ];

        assert_eq!(success_count(&reports), 3);
        assert_eq!(failure_count(&reports), 1);
        assert_eq!(total_attempts(&reports), 9);

        match slowest_job(&reports) {
            Some(slowest) => assert_eq!(slowest.id(), 4),
            None => panic!("expected Some(slowest) for non-empty reports"),
        }

        // Successful elapsed times: (10 + 25 + 40) / 3 = 25.0 ms
        let tolerance = 1e-9;
        match avg_success_elapsed_ms(&reports) {
            Some(avg) => assert!((avg - 25.0).abs() < tolerance, "expected ~25.0, got {avg}"),
            None => panic!("expected Some(avg) when successful reports exist"),
        }
    }
}
