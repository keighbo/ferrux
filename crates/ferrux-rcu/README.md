# `ferrux-rcu`

Zero-dependency, `#![no_std]`, `#![forbid(unsafe_code)]` Rust replacement for Linux `kernel/rcu/`, `kernel/smp.c`, and `kernel/locking/lockdep.c`.

## Modules

- `src/rcu.rs`: `RcuDomain`, `RcuCpuState`, and `RcuCallback` — per-CPU quiescent-state tracking, `rcu_read_lock` / `rcu_read_unlock` nesting checks, grace-period advancement, bounded `call_rcu` callback batching, `synchronize_rcu_is_complete`, deterministic callback draining, invariant verification, and state hashing.
- `src/smp.rs`: `CpuMask`, `IpiRequest`, and `SmpIpiQueue` — fixed-width CPU masks and deterministic `smp_call_function_many` IPI broadcast/ack tracking.
- `src/lockdep.rs`: `LockClassId`, `LockdepError`, and `LockdepGraph` — per-CPU lock acquisition stack validation, strict LIFO unlock checks, recursive lock detection, and iterative DFS AB-BA deadlock cycle detection before committing edges.

## Verification

```sh
cargo test -p ferrux-rcu
cargo clippy -p ferrux-rcu --all-targets -- -D warnings
```
