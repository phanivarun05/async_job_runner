use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum JobError {
    Transient(String),
    Timeout { job: u32, ms: u64 },
    Join(String),
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JobError::Transient(m) => write!(f, "Transient Error: {m}"),
            JobError::Timeout { job, ms } => {
                write!(f, "Job {job} timed out after {ms} ms.")
            }
            JobError::Join(m) => write!(f, "failed to join job: {m}"),
        }
    }
}

impl std::error::Error for JobError {}

impl From<tokio::task::JoinError> for JobError {
    fn from(value: tokio::task::JoinError) -> Self {
        JobError::Join(value.to_string())
    }
}
