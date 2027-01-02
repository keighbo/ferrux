#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod lockdep;
pub mod rcu;
pub mod smp;

pub use lockdep::{LockClassId, LockdepError, LockdepGraph, MAX_LOCK_CLASSES, MAX_LOCK_DEPTH};
pub use rcu::{MAX_CPUS, MAX_RCU_CALLBACKS, RcuCallback, RcuCpuState, RcuDomain};
pub use smp::{CpuMask, IpiRequest, MAX_IPI_REQUESTS, SmpIpiQueue};
