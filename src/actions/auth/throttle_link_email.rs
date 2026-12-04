use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

pub enum LinkCooldown {
    /// Send now; the next send opens after `resend_in` seconds.
    Ready { resend_in: i64 },
    /// Too soon; the next send opens after `seconds`.
    Waiting { seconds: i64 },
}

impl LinkCooldown {
    pub fn seconds(&self) -> i64 {
        match self {
            Self::Ready { resend_in } => *resend_in,
            Self::Waiting { seconds } => *seconds,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Sends {
    count: i64,
    next_at: Timestamp,
}

/// Each send of the same link email waits 30 seconds longer than the last; an hour of quiet starts over.
pub async fn throttle_link_email(subject: &str) -> laravel::Result<LinkCooldown> {
    let key = format!("link-cooldown:{subject}");
    let sends: Option<Sends> = cache::get(&key).await?;
    let now = laravel::now().timestamp();

    if let Some(sends) = &sends
        && sends.next_at.is_future()
    {
        return Ok(LinkCooldown::Waiting {
            seconds: now.diff_in_seconds(&sends.next_at).max(1),
        });
    }

    let count = sends.map_or(1, |sends| sends.count + 1);
    let resend_in = 30 * count;
    let next_at = laravel::now().plus(resend_in.seconds()).timestamp();
    cache::put(&key, Sends { count, next_at }, 1.hour()).await?;

    Ok(LinkCooldown::Ready { resend_in })
}
