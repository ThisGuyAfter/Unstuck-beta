//! One-step-at-a-time session. Time is derived from timestamps, so a phone
//! that sleeps in the background does not lose count.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Pending,
    Done,
    Skipped,
}

#[derive(Debug, Clone)]
pub struct FocusStep {
    pub text: String,
    pub seconds: u64,
    pub state: StepState,
    spent_ms: u64,
}

#[derive(Debug, Clone)]
pub struct Focus {
    pub steps: Vec<FocusStep>,
    current: usize,
    running_since: Option<u64>,
}

impl Focus {
    pub fn new(steps: &[(String, u32)]) -> Option<Focus> {
        if steps.is_empty() {
            return None;
        }
        let steps = steps
            .iter()
            .map(|(t, m)| FocusStep {
                text: t.clone(),
                seconds: u64::from(*m) * 60,
                state: StepState::Pending,
                spent_ms: 0,
            })
            .collect();
        Some(Focus {
            steps,
            current: 0,
            running_since: None,
        })
    }

    pub fn index(&self) -> usize {
        self.current
    }
    pub fn current(&self) -> &FocusStep {
        &self.steps[self.current]
    }
    pub fn is_running(&self) -> bool {
        self.running_since.is_some()
    }
    pub fn start(&mut self, now_ms: u64) {
        self.running_since.get_or_insert(now_ms);
    }
    pub fn pause(&mut self, now_ms: u64) {
        if let Some(since) = self.running_since.take() {
            self.steps[self.current].spent_ms += now_ms.saturating_sub(since);
        }
    }
    pub fn remaining_seconds(&self, now_ms: u64) -> u64 {
        let live = self.running_since.map_or(0, |s| now_ms.saturating_sub(s));
        let step = self.current();
        step.seconds.saturating_sub((step.spent_ms + live) / 1000)
    }
    pub fn add_time(&mut self, seconds: u64) {
        self.steps[self.current].seconds += seconds;
    }
    pub fn go_to(&mut self, index: usize, now_ms: u64) {
        self.pause(now_ms);
        self.current = index.min(self.steps.len() - 1);
    }
    pub fn previous(&mut self, now_ms: u64) {
        self.go_to(self.current.saturating_sub(1), now_ms);
    }
    pub fn complete(&mut self, now_ms: u64) {
        self.finish(StepState::Done, now_ms);
    }
    pub fn skip(&mut self, now_ms: u64) {
        self.finish(StepState::Skipped, now_ms);
    }
    fn finish(&mut self, state: StepState, now_ms: u64) {
        self.pause(now_ms);
        self.steps[self.current].state = state;
        self.go_to(self.current + 1, now_ms);
    }
    pub fn done_count(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| s.state == StepState::Done)
            .count()
    }
}
