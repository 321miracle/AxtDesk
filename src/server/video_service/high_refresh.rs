use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct HighRefreshPacer {
    deadline: Option<Instant>,
}

impl HighRefreshPacer {
    pub(super) fn wait(&mut self, frame_started: Instant, period: Duration) {
        let now = Instant::now();
        let deadline = next_deadline(self.deadline, frame_started, period, now);
        self.deadline = Some(deadline);
        if let Some(delay) = deadline.checked_duration_since(now) {
            std::thread::sleep(delay);
        }
    }

    pub(super) fn reset(&mut self) {
        self.deadline = None;
    }
}

fn next_deadline(
    previous: Option<Instant>,
    started: Instant,
    period: Duration,
    now: Instant,
) -> Instant {
    let next = previous.unwrap_or(started) + period;
    if now.saturating_duration_since(next) >= period {
        now
    } else {
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_wakeups_do_not_accumulate_or_create_a_catchup_burst() {
        let start = Instant::now();
        let period = Duration::from_secs_f64(1.0 / 144.0);
        let mut deadline = None;
        for frame in 0..144 {
            let started = start + period * frame + Duration::from_micros(200);
            let now = started + Duration::from_millis(2);
            let next = next_deadline(deadline, start, period, now);
            assert_eq!(next, start + period * (frame + 1));
            deadline = Some(next);
        }
        let after_stall = start + Duration::from_secs(2);
        assert_eq!(
            next_deadline(deadline, start, period, after_stall),
            after_stall
        );
    }
}
