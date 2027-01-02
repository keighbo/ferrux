# Tracker Fragment — `block/blk-core.c`, `block/blk-mq.c`

- **Branch:** `feat/block-blk-mq`
- **Base:** `8c344930b7f59b824e2456409cfe2c14a01859d2`
- **Crate Owned:** `crates/ferrux-blk`
- **Status:** Partial (core `blk-mq` state machine, tag allocator, flush/barrier ordering, completion FIFO, tests, and README complete; root `Cargo.toml` membership and `ferrux-kernel` / `ferrux-drivers-virtio` / `ferrux-nvme` wiring pending)

## What Changed

- **`crates/ferrux-blk`:** New zero-dependency `#![no_std]`, `#![forbid(unsafe_code)]` crate reusing `ferrux-types` (`Errno`, `DeterministicHasher`). Implements `ReqOp` (`Read`, `Write`, `Flush`, `Discard`), `BioFlags` (`FUA`, `PREFLUSH`, `SYNC`), `Bio`, `QueueLimits`, `RequestTag`, `Request`, `Completion`, `QueueStats`, and `RequestQueue<SW_QUEUES, HW_QUEUES, QUEUE_DEPTH, SW_CAP, COMPLETION_CAP>` with per-CPU staging queues, hardware dispatch tag pools, flush/barrier ordering, `freeze`/`unfreeze`, bounded completion FIFO, `verify_invariants`, and `hash_state`.
- **Tests & Docs:** Added `crates/ferrux-blk/tests/blk_it.rs` (4 integration tests covering limits/bounds, tag depth + FIFO completion + stats, flush barrier ordering, and freeze/unfreeze + deterministic hashing) and `crates/ferrux-blk/README.md`.

## Remaining Wiring Steps

1. Add `"crates/ferrux-blk"` to workspace `members` in root `Cargo.toml` after concurrent tracks merge.
2. Adapt `ferrux-drivers-virtio` and `ferrux-nvme` submission/completion paths to consume `RequestQueue::dispatch_next` and `RequestQueue::complete`.
3. Wire block device `read`/`write`/`fsync` paths in `ferrux-kernel` / `ferrux-vfs` through `RequestQueue::submit_bio`.
