# Tracker Fragment: RCU, SMP & Locking (`ferrux-rcu`)

Branch: `feat/kernel-rcu-locking` (base `8c344930b7f59b824e2456409cfe2c14a01859d2`).

| Linux File | Ferrux Crate | Status | Notes |
|---|---|---|---|
| `kernel/rcu/` (`tree.c`) | `crates/ferrux-rcu` | Partial (standalone crate complete; unwired) | Added `rcu` module (`RcuDomain`, `RcuCpuState`, `RcuCallback`) with per-CPU quiescent-state tracking, `rcu_read_lock`/`rcu_read_unlock` nesting checks, grace-period advancement, bounded `call_rcu` batching, `synchronize_rcu_is_complete`, deterministic draining, `verify_invariants`, and `hash_state`. |
| `kernel/smp.c` | `crates/ferrux-rcu` | Partial (standalone crate complete; unwired) | Added `smp` module (`CpuMask`, `IpiRequest`, `SmpIpiQueue`) with `smp_call_function_many` and per-CPU IPI acknowledgement retirement. |
| `kernel/locking/` (`lockdep.c`) | `crates/ferrux-rcu` | Partial (standalone crate complete; unwired) | Added `lockdep` module (`LockClassId`, `LockdepError`, `LockdepGraph`) with per-CPU LIFO lock stacks, recursive lock rejection, and iterative DFS AB-BA deadlock cycle detection prior to edge commit. |
