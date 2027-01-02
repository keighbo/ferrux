# `ferrux-overlayfs`

Deterministic, `#![no_std]`, `#![forbid(unsafe_code)]`, heap-free Linux OverlayFS (`fs/overlayfs/`) crate for Ferrux.

## Modules

- **`layer.rs`** — `OverlayLayer` (`MAX_LAYER_ENTRIES = 64`, `MAX_PATH_LEN = 64`, `MAX_FILE_BYTES = 256`), `EntryKind` (`Dir { opaque }`, `Regular`, `Symlink`, `Whiteout` representing Linux `c 0/0`), `OverlayStat`, `normalize_path`, `parent_dir`, and `base_name`.
- **`lib.rs`** — `OverlayFs` stacking `upper` (read-write), `work` (copy-up staging), and up to `MAX_LOWER_LAYERS = 4` read-only `lower` layers:
  - Deterministic lookup precedence (`upper` > `lower[0]` > `lower[1]` > ...).
  - Copy-up on write and truncate staged atomically through `work` (leaving `lower` untouched and `work` clean).
  - Whiteout char-device tombstones (`c 0/0`) hiding lower entries on `unlink`/`rmdir`, and `mkdir` over a whiteout marking the new directory `opaque`.
  - Opaque directories (`trusted.overlay.opaque`) blocking lower directory merging.
  - Merged `readdir` with whiteout filtering, opaque boundaries, deduplication, and deterministic lexicographic sorting.
  - `verify_invariants` (including quiescent empty `work` check) and `hash_state`.

## Verification

Run in an isolated workspace containing `ferrux-types` and `ferrux-overlayfs`:

```sh
cargo test -p ferrux-overlayfs
cargo clippy -p ferrux-overlayfs --all-targets -- -D warnings
```
