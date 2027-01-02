# `ferrux-blk`

Deterministic, fixed-capacity, `#![no_std]`, `#![forbid(unsafe_code)]`, zero-heap Linux `blk-mq` block layer model (`block/blk-core.c`, `block/blk-mq.c`).

## Capabilities

- **`Bio` & `ReqOp`:** Supports `Read`, `Write`, `Flush`, and `Discard` with `BioFlags` (`FUA`, `PREFLUSH`, `SYNC`) and strict `QueueLimits` validation (logical block size power of 2 >= 512, max sectors per request, overflow/capacity bounds, zero-sector flush check).
- **Software/Hardware Multi-Queue:** Per-CPU software staging queues (`blk_mq_ctx`) deterministically mapped to hardware dispatch queues (`blk_mq_hw_ctx`) with bounded tag allocation (`RequestTag`) up to `QUEUE_DEPTH` (`Errno::Eagain` when exhausted).
- **Flush / Barrier Ordering:** `Flush` and `REQ_PREFLUSH` requests wait for all prior in-flight write/discard requests on the target hardware queue, and subsequent requests cannot bypass an in-flight barrier.
- **Completion FIFO & Control:** Deterministic bounded completion FIFO, `freeze`/`unfreeze`, cumulative `QueueStats`, `verify_invariants`, and FNV-1a `hash_state`.

## Verification

Tested via an isolated `/tmp` workspace containing `ferrux-types` and `ferrux-blk`:

```sh
cargo test -p ferrux-blk
cargo clippy -p ferrux-blk --all-targets -- -D warnings
```
