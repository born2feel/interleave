//! Two workers share one atomic order store. A deployment changes worker B.
use crate::schedule::Schedule;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    V1,
    V2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worker {
    A,
    B,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Rename,
    Bridge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub initial: Version,
    pub target: Version,
    pub switch_at: u64,
    pub first: Worker,
    pub retry: Worker,
    pub drop_ack: bool,
}

pub const CASES: [(&str, Scenario); 4] = [
    ("v1", Scenario::new(Version::V1, Version::V1)),
    ("v2", Scenario::new(Version::V2, Version::V2)),
    ("rolling", Scenario::new(Version::V1, Version::V2)),
    ("rollback", Scenario::new(Version::V2, Version::V1)),
];

impl Scenario {
    /// The ID describes the workload inputs, independent of policy and sweep order.
    pub fn id(&self) -> String {
        let version = |v| match v {
            Version::V1 => "v1",
            Version::V2 => "v2",
        };
        let worker = |w| match w {
            Worker::A => 'a',
            Worker::B => 'b',
        };
        format!(
            "{}-{}-t{}-{}{}-{}",
            version(self.initial),
            version(self.target),
            self.switch_at,
            worker(self.first),
            worker(self.retry),
            if self.drop_ack { "lost" } else { "ack" }
        )
    }

    /// Parse a canonical ID. The library can schedule arbitrary u64 switch ticks.
    pub fn from_id(id: &str) -> Option<Self> {
        let mut parts = id.split('-');
        let version = |v| match v {
            "v1" => Some(Version::V1),
            "v2" => Some(Version::V2),
            _ => None,
        };
        let initial = version(parts.next()?)?;
        let target = version(parts.next()?)?;
        let tick = parts.next()?.strip_prefix('t')?;
        let switch_at = tick.parse::<u64>().ok()?;
        if tick != switch_at.to_string() {
            return None;
        }
        let [first, retry] = *parts.next()?.as_bytes() else {
            return None;
        };
        let worker = |w| match w {
            b'a' => Some(Worker::A),
            b'b' => Some(Worker::B),
            _ => None,
        };
        let drop_ack = match parts.next()? {
            "lost" => true,
            "ack" => false,
            _ => return None,
        };
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            initial,
            target,
            switch_at,
            first: worker(first)?,
            retry: worker(retry)?,
            drop_ack,
        })
    }

    pub const fn new(initial: Version, target: Version) -> Self {
        Self {
            initial,
            target,
            switch_at: 3,
            first: Worker::A,
            retry: Worker::B,
            drop_ack: true,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub orders: usize,
    pub trace: Vec<String>,
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.orders == 1
    }
}

enum Event {
    Switch,
    Submit(Worker),
    Ack,
    Timeout,
}

#[derive(Default)]
struct Store {
    keys: BTreeSet<String>,
    orders: usize,
}

impl Store {
    // Checking keys, creating the order and recording markers form one atomic step.
    fn submit(&mut self, request: u64, version: Version, policy: Policy) -> String {
        let legacy = format!("req:{request}");
        let current = format!("order:{request}");
        let keys = match (version, policy) {
            (Version::V1, _) => vec![legacy],
            (Version::V2, Policy::Rename) => vec![current],
            (Version::V2, Policy::Bridge) => vec![legacy, current],
        };
        if let Some(key) = keys.iter().find(|k| self.keys.contains(*k)) {
            return format!("found {key}, skipped duplicate");
        }
        self.orders += 1;
        let action = format!("created order #{}, wrote {}", self.orders, keys.join(" + "));
        self.keys.extend(keys);
        action
    }
}

/// Execute request 42 once, retrying at most once if the first reply is lost.
pub fn run(case: Scenario, policy: Policy) -> Outcome {
    let mut queue = Schedule::default();
    // Deployment wins ties against both client events.
    if case.initial != case.target {
        queue.after(case.switch_at, Event::Switch);
    }
    queue.after(1, Event::Submit(case.first));
    queue.after(5, Event::Timeout);

    let mut b = case.initial;
    let mut store = Store::default();
    let mut trace = Vec::new();
    let mut acknowledged = false;
    let mut attempted = false;
    while let Some((tick, event)) = queue.step() {
        let message = match event {
            Event::Switch => {
                b = case.target;
                format!("worker B switched to {b:?}")
            }
            Event::Submit(worker) => {
                let version = match worker {
                    Worker::A => case.initial,
                    Worker::B => b,
                };
                let action = store.submit(42, version, policy);
                if attempted || !case.drop_ack {
                    queue.after(1, Event::Ack);
                }
                let lost = !attempted && case.drop_ack;
                attempted = true;
                format!(
                    "{worker:?}/{version:?}  {action}{}",
                    if lost { ", reply lost" } else { "" }
                )
            }
            Event::Ack => {
                acknowledged = true;
                "client received reply".to_owned()
            }
            Event::Timeout if acknowledged => continue,
            Event::Timeout => {
                queue.after(0, Event::Submit(case.retry));
                "timeout, retrying request 42".to_owned()
            }
        };
        trace.push(format!("t={tick}  {message}"));
    }
    Outcome {
        orders: store.orders,
        trace,
    }
}

/// Both transition directions, seven switch ticks, all routes and both reply outcomes.
pub fn matrix() -> impl Iterator<Item = Scenario> {
    let mut cases = Vec::new();
    for (initial, target) in [(Version::V1, Version::V2), (Version::V2, Version::V1)] {
        for switch_at in 0..=6 {
            for first in [Worker::A, Worker::B] {
                for retry in [Worker::A, Worker::B] {
                    for drop_ack in [false, true] {
                        cases.push(Scenario {
                            initial,
                            target,
                            switch_at,
                            first,
                            retry,
                            drop_ack,
                        });
                    }
                }
            }
        }
    }
    cases.into_iter()
}
