# Design note 001 · A retry across an upgrade

**Status** — Implemented in 0.0.1. Persistence and replay from a file are planned for 0.1.

## The question

Can a retry produce a second order when the deduplication key changes between attempts? A useful experiment must isolate the transition. Both homogeneous versions must pass. The failing and repaired runs must receive the same external events.

## Model

```mermaid
flowchart LR
    C[Client] -->|request 42| A[Worker A]
    C -->|retry 42| B[Worker B]
    Q[Virtual clock] -->|switch version| B
    A --> S[(Atomic order store)]
    B --> S
    S --> O[Count committed orders]
```

- `src/schedule.rs` provides a single-threaded queue ordered by virtual tick and then insertion order. An event can enqueue another at the current tick. Time advances only when an event is removed.
- `src/orders.rs` models a request, a reply, a timeout, a switch and two marker policies. Worker A keeps its initial version. Worker B switches once on transition runs. Both share the same store across the switch.
- `src/main.rs` selects a scenario, formats results and translates violations into process exit codes. Tests in `tests/` exercise both the library and the compiled binary.

## Execution contract

| Tick | Action |
| --- | --- |
| 0–6 | On transition runs, B switches at exactly one selected tick. The switch is scheduled first and wins ties. |
| 1 | A or B handles request 42. A successful insert and the marker write are atomic. |
| 2 | The first reply arrives unless it was dropped. |
| 5 | If no reply arrived, the client retries once on A or B. |
| 6 | The retry reply arrives if there was a retry. |

A fixed build and fixed input use no wall clock, external I/O, threads or random choices. Re-running a case recomputes the trace. There is no saved trace reader yet.

## Why the bridge works here

| Worker | Reads | Writes on a miss |
| --- | --- | --- |
| v1 | `req:42` | `req:42` |
| v2, rename | `order:42` | `order:42` |
| v2, bridge | Either marker | Both markers |

For a workload that uses the bridge from the first v2 write, every creation leaves a legacy marker. All workers check that marker. A later retry therefore finds the first order even if the worker changes version.

This argument assumes atomic check-and-write, unique logical request IDs, no marker expiry and no pre-existing v2-only records. A rollout after v2-only writes would need a migration strategy before rolling back. Concurrent non-atomic inserts, partitions and replica lag are separate experiments.

## Independent check of the sweep

In each direction, a duplicate requires a lost reply and two attempts with different marker formats.

- Switch at tick 0 or 1 — B already runs the target during the first attempt. Routes A→B and B→A cross versions. That gives 2 × 2 = 4 failures per direction.
- Switch at ticks 2 through 5 — the first attempt always uses the initial version. Retries on B cross versions. That gives 4 × 2 = 8 per direction.
- Switch at tick 6 — both attempts use the initial version. No failures.

Both directions give 2 × (4 + 8) = **24** failures. The tests check the outcome of each schedule independently of the aggregate count.

## Why start with an event queue?

A two-worker model lets us account for every ordering by hand and test the oracle independently. It fits in a standard-library Rust package. A transport simulator becomes worth evaluating once a second workload requires realistic network semantics.

[Read the roadmap](../ROADMAP.md) · [Run the experiment](../README.md)
