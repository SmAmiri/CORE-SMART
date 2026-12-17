//! Relative-time buckets for the start page (ADR-0035).
//!
//! Pure arithmetic only: the kernel never formats locale text, so the
//! caller formats the bucket (`count` where one is emitted) with Fluent.

/// How long ago a timestamp (milliseconds since epoch) was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelativeBucket {
    Today,
    Yesterday,
    Days(u64),
    Weeks(u64),
    Months(u64),
}

/// Bucket `then_ms` relative to `now_ms`. Future timestamps count as today.
pub fn bucket(then_ms: u64, now_ms: u64) -> RelativeBucket {
    const DAY: u64 = 86_400_000;
    let delta = now_ms.saturating_sub(then_ms);
    let days = delta / DAY;
    match days {
        0 => RelativeBucket::Today,
        1 => RelativeBucket::Yesterday,
        d if d < 7 => RelativeBucket::Days(d),
        d if d < 30 => RelativeBucket::Weeks(d / 7),
        d => RelativeBucket::Months(d / 30),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 400 * 86_400_000;

    #[test]
    fn buckets() {
        assert_eq!(bucket(NOW, NOW), RelativeBucket::Today);
        assert_eq!(bucket(NOW + 1_000, NOW), RelativeBucket::Today);
        assert_eq!(bucket(NOW - 86_400_000, NOW), RelativeBucket::Yesterday);
        assert_eq!(bucket(NOW - 3 * 86_400_000, NOW), RelativeBucket::Days(3));
        assert_eq!(bucket(NOW - 14 * 86_400_000, NOW), RelativeBucket::Weeks(2));
        assert_eq!(
            bucket(NOW - 90 * 86_400_000, NOW),
            RelativeBucket::Months(3)
        );
    }
}
