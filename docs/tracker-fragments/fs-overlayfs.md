# Tracker Fragment: OverlayFS (`fs-overlayfs`)

**Branch:** `feat/fs-overlayfs` (base `main` at `8c344930b7f59b824e2456409cfe2c14a01859d2`)
**Scope:** `crates/ferrux-overlayfs/`, `docs/tracker-fragments/fs-overlayfs.md` (zero edits to root `Cargo.toml`, `ferrux-procnet*`, or `.github/workflows/`).

## Verified Status

Implemented standalone `#![no_std]`, `#![forbid(unsafe_code)]`, heap-free, zero-third-party-dep `ferrux-overlayfs` reusing `ferrux-types`:

- **`crates/ferrux-overlayfs/src/layer.rs`**: `OverlayLayer`, `LayerEntry`, `EntryKind` (`Dir { opaque }`, `Regular`, `Symlink`, `Whiteout` `c 0/0`), `OverlayStat`, `normalize_path`, `parent_dir`, `base_name`, `verify_invariants`, and `hash_into`.
- **`crates/ferrux-overlayfs/src/lib.rs`**: `OverlayFs` (`upper`, `work`, `lower` stack up to `MAX_LOWER_LAYERS = 4`), `LayerOrigin`, `LookupHit`, `ReaddirEntry`, `OverlayStats`, deterministic lookup precedence, copy-up on write/truncate via `work`, whiteouts on `unlink`/`rmdir`, `mkdir` over whiteout setting `opaque`, `set_opaque`, merged deduplicated sorted `readdir`, `verify_invariants`, and `hash_state`.
- **`crates/ferrux-overlayfs/tests/overlayfs_it.rs`** and **`crates/ferrux-overlayfs/README.md`** added.

## Test & Lint Results (Isolated `/tmp` Workspace)

- `cargo test -p ferrux-overlayfs`: **5 passed, 0 failed** (`tests/overlayfs_it.rs`)
- `cargo clippy -p ferrux-overlayfs --all-targets -- -D warnings`: **0 warnings, 0 errors**

## Follow-Up Wiring Notes

1. Add `"crates/ferrux-overlayfs"` to workspace `members` in root `Cargo.toml`.
2. Wire `OverlayFs` into `ferrux-mount` / `ferrux-kernel` when multi-layer root mounts are enabled.
3. Update `docs/LINUX_REWRITE_TRACKER.md` row for `fs/overlayfs/`.
