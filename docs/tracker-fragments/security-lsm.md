# Tracker Fragment: `security/selinux/` & `security/apparmor/` (`ferrux-lsm`)

Branch: `feat/security-lsm` (base `8c344930b7f59b824e2456409cfe2c14a01859d2`)
Owned paths: `crates/ferrux-lsm/`, `docs/tracker-fragments/security-lsm.md`

## Verified Status Updates

| Linux Path | Ferrux Path(s) | Previous Status | Updated Status | Summary |
| :--- | :--- | :--- | :--- | :--- |
| `security/selinux/`, `security/apparmor/` | `crates/ferrux-lsm/Cargo.toml`, `crates/ferrux-lsm/src/lib.rs`, `crates/ferrux-lsm/tests/lsm_it.rs`, `crates/ferrux-lsm/README.md` | Not Started | **Partial** | Added `#![no_std]`, `#![forbid(unsafe_code)]`, zero-third-party-dep `ferrux-lsm` crate reusing `ferrux-types`: bounded ASCII `Label`/`SecurityContext` (SELinux `user:role:type:level:categories` and AppArmor profile constructors), `ObjectClass` and `PermMask` bitmasks, fail-closed default deny, `EnforcementMode::Enforcing` vs `Permissive`, deterministic AVC with hit/miss/eviction counters and policy-reload invalidation, exec `TypeTransition` resolution, bounded `AuditRecord` ring buffer, `verify_invariants()`, and FNV-1a `hash_state()`. |

## Explicit Remaining Gaps

- Root `Cargo.toml` was intentionally left untouched to avoid sibling merge conflicts; register `crates/ferrux-lsm` in root workspace members during sequential merge integration.
- Binary SELinux policyDB / CIL parsing and AppArmor path-glob profile parsing are not yet implemented.
- Kernel LSM hook wiring (`security_file_open`, `security_bprm_set_creds`, `security_socket_connect`) into `ferrux-kernel` remains open.

## Verification

- Isolated `/tmp/ferrux-lsm-ws` workspace with exact root `[workspace.lints]`:
  - `cargo test -p ferrux-lsm`: **4 passed; 0 failed; 0 ignored**
  - `cargo clippy -p ferrux-lsm --all-targets -- -D warnings`: **0 warnings / exit 0**
