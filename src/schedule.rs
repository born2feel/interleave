//! A virtual clock with FIFO ordering for events scheduled at the same tick.
use std::collections::{BTreeMap, VecDeque};

pub struct Schedule<E> {
    now: u64,
    pending: BTreeMap<u64, VecDeque<E>>,
}

impl<E> Default for Schedule<E> {
    fn default() -> Self {
        Self {
            now: 0,
            pending: BTreeMap::new(),
        }
    }
}

impl<E> Schedule<E> {
    pub fn now(&self) -> u64 {
        self.now
    }

    /// Enqueue relative to the current tick. A zero delay still respects FIFO.
    /// Panics if the resulting time exceeds the u64 tick range.
    pub fn after(&mut self, delay: u64, event: E) {
        let tick = self.now.checked_add(delay).expect("virtual time overflow");
        self.pending.entry(tick).or_default().push_back(event);
    }

    /// Advance to the next scheduled event, leaving an empty clock unchanged.
    pub fn step(&mut self) -> Option<(u64, E)> {
        let mut first = self.pending.first_entry()?;
        self.now = *first.key();
        let event = first.get_mut().pop_front().expect("nonempty time bucket");
        if first.get().is_empty() {
            first.remove_entry();
        }
        Some((self.now, event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jumps_over_idle_time_and_preserves_tie_order() {
        let mut q = Schedule::default();
        q.after(100, 'd');
        q.after(1, 'a');
        q.after(1, 'b');
        assert_eq!(q.step(), Some((1, 'a')));
        q.after(0, 'c');
        assert_eq!(q.step(), Some((1, 'b')));
        assert_eq!(q.step(), Some((1, 'c')));
        assert_eq!(q.step(), Some((100, 'd')));
        assert_eq!(q.step(), None);
        assert_eq!(q.now(), 100);
    }

    #[test]
    #[should_panic(expected = "virtual time overflow")]
    fn time_cannot_wrap() {
        let mut q = Schedule::default();
        q.after(u64::MAX, ());
        q.step();
        q.after(1, ());
    }
}
