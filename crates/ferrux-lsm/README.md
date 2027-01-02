# ferrux-lsm

Deterministic `#![no_std]`, `#![forbid(unsafe_code)]`, zero-heap Linux Security Module (LSM) / Mandatory Access Control (MAC) policy framework covering SELinux (`security/selinux/`) and AppArmor (`security/apparmor/`) semantics.

## Implemented Semantics

- Bounded ASCII `Label` (`MAX_LABEL_LEN = 32`) and `SecurityContext` supporting SELinux-style (`user:role:type:level:categories`) and AppArmor-style profile contexts (`SecurityContext::profile`).
- `ObjectClass` (`File`, `Dir`, `Process`, `Socket`, `Ipc`, `Key`, `Capability`) and `PermMask` constants.
- Fail-closed default deny: missing allow rules deny all requested bits.
- `EnforcementMode::Enforcing` (returns `Err(Errno::Eacces)`) vs `EnforcementMode::Permissive` (logs denial, increments `permissive_allows`, returns `Ok(())`).
- Deterministic Access Vector Cache (AVC) with hit/miss tracking, FIFO eviction on capacity pressure, and full invalidation on rule updates or `reload_policy()`.
- Execution `TypeTransition` resolution (`compute_exec_transition`) and bounded `AuditRecord` ring buffer.
- `verify_invariants()` and deterministic FNV-1a `hash_state()`.

## Verification

Verified in an isolated workspace with workspace lints (`unsafe_code = "forbid"`, `unwrap_used`/`expect_used`/`panic`/`indexing_slicing`/`arithmetic_side_effects = "deny"`):

```sh
cargo test -p ferrux-lsm
cargo clippy -p ferrux-lsm --all-targets -- -D warnings
```
