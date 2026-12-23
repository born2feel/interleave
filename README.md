# Interleave

**Both releases pass. Will they work together during a rollout?**

Interleave is a Rust prototype for testing rolling upgrades and rollbacks under reproducible failures. Its first experiment follows a single order through a lost reply, a deployment and a retry.

[Run the experiment](#run-the-experiment) · [How it works](docs/design.md) · [Roadmap](ROADMAP.md) · [First sprint](docs/sprint-01.md)

## One request, two orders

Worker A commits request 42 and loses the reply. Before the client retries, worker B upgrades. The new code looks for `order:42`. The old code wrote `req:42`. Both workers accept the same request.

```text
Time    Client               Worker A · v1         Worker B             Shared store
  1     submit 42 ─────────► create order #1 ─────────────────────────► req:42
        reply lost           ×
  3                                                v1 → v2
  5     retry 42 ────────────────────────────────► create order #2 ──► order:42
  6     receive reply ◄────────────────────────────┘
```

The compatibility fix is small. During the transition, v2 checks both keys and writes both when it creates an order. This also lets an older worker recognize a request after rollback.

## Run the experiment

Use stable Rust with Cargo and a native linker. The package has no third-party dependencies. From the repository root run

```sh
cargo run --locked --offline -- demo
```

```text
Scenario      Rename        Bridge
v1            PASS (1)      PASS (1)
v2            PASS (1)      PASS (1)
rolling       FAIL (2)      PASS (1)
rollback      FAIL (2)      PASS (1)
```

Numbers in parentheses count committed orders. **Rename** switches the key immediately. **Bridge** keeps both formats readable during the transition.

| Command after `cargo run --` | What you get | Exit |
| --- | --- | --- |
| `demo` | Side-by-side comparison of four cases | 0 |
| `check rolling` | The failing sequence above | 1 |
| `check rollback --bridge` | The reverse transition with the fix | 0 |
| `sweep` | 24 failures across 112 scenarios | 1 |
| `sweep --bridge` | 0 failures across the same 112 scenarios | 0 |

`check` also accepts `v1`, `v2` and `rollback`. Exit 1 signals a violated invariant. Invalid arguments exit 2. The demo always exits 0 so it can display both policies.

## Reproduce a sweep failure

The sweep prints a command for its first failure. Run the same case twice to isolate the effect of the repair.

```sh
cargo run -- check v1-v2-t0-ab-lost
cargo run -- check v1-v2-t0-ab-lost --bridge
```

Read `v1-v2-t0-ab-lost` from left to right. B switches from v1 to v2 at tick 0. A handles the first attempt, B handles a retry, and the first reply is lost. Change `lost` to `ack` for a delivered reply. The route still records the intended retry worker even when the retry never runs.

IDs come from inputs and stay the same across policies and sweep orderings. The CLI accepts unsigned decimal ticks without leading zeroes up to the maximum `u64`. The built-in sweep uses only ticks 0 through 6. For homogeneous controls the tick is recorded but no switch occurs.

## What did we cover?

The sweep enumerates **2** upgrade directions × **7** switch times × **2** initial workers × **2** retry workers × **2** reply outcomes. Each run checks that one logical request creates exactly one order. The counts describe this bounded matrix. They do not estimate a production failure rate.

The workers share an in-memory store with atomic writes. Versions are two implementations in the same build. This prototype has no external process runner, production traffic capture, persisted replay or automatic fault minimization. The [next milestone](docs/sprint-01.md) makes a failure portable between a CI job and a developer's machine.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --locked --offline
```

See [Contributing](CONTRIBUTING.md) for fixture design and review checks. The Rust API is experimental and the package is unpublished.
