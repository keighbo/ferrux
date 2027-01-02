use ferrux_types::{DeterministicHasher, Errno};

use crate::rcu::MAX_CPUS;

/// Maximum pending SMP cross-CPU IPI function-call requests.
pub const MAX_IPI_REQUESTS: usize = 32;

/// Fixed-width CPU affinity/target bitmask covering CPUs `0..MAX_CPUS` (`kernel/smp.c`).
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct CpuMask(pub u32);

impl CpuMask {
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    #[must_use]
    pub const fn from_online_count(count: usize) -> Self {
        let clamped = if count > MAX_CPUS { MAX_CPUS } else { count };
        if clamped == 32 {
            Self(u32::MAX)
        } else {
            Self((1u32 << clamped).saturating_sub(1))
        }
    }

    #[must_use]
    pub const fn contains(self, cpu: usize) -> bool {
        if cpu >= MAX_CPUS {
            return false;
        }
        (self.0 & (1u32 << cpu)) != 0
    }

    pub const fn set(&mut self, cpu: usize) -> Result<(), Errno> {
        if cpu >= MAX_CPUS {
            return Err(Errno::Einval);
        }
        self.0 |= 1u32 << cpu;
        Ok(())
    }

    pub const fn clear(&mut self, cpu: usize) -> Result<(), Errno> {
        if cpu >= MAX_CPUS {
            return Err(Errno::Einval);
        }
        self.0 &= !(1u32 << cpu);
        Ok(())
    }

    #[must_use]
    pub const fn count(self) -> usize {
        self.0.count_ones() as usize
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// Deterministic representation of an `smp_call_function_many` cross-CPU IPI request.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct IpiRequest {
    pub seq: u64,
    pub source_cpu: usize,
    pub target_mask: CpuMask,
    pub pending_mask: CpuMask,
    pub function_tag: u32,
}

/// Deterministic `#![no_std]` SMP IPI call-function broadcast queue (`kernel/smp.c`).
#[derive(Debug, Clone)]
pub struct SmpIpiQueue {
    slots: [Option<IpiRequest>; MAX_IPI_REQUESTS],
    next_seq: u64,
    len: usize,
}

impl Default for SmpIpiQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl SmpIpiQueue {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [None; MAX_IPI_REQUESTS],
            next_seq: 1,
            len: 0,
        }
    }

    #[must_use]
    pub const fn pending_count(&self) -> usize {
        self.len
    }

    /// Enqueues a cross-CPU IPI targeting all bits in `targets` (optionally excluding `source_cpu`).
    pub fn smp_call_function_many(
        &mut self,
        source_cpu: usize,
        mut targets: CpuMask,
        exclude_self: bool,
        function_tag: u32,
    ) -> Result<Option<u64>, Errno> {
        if source_cpu >= MAX_CPUS {
            return Err(Errno::Einval);
        }
        if exclude_self {
            targets.clear(source_cpu)?;
        }
        if targets.is_empty() {
            return Ok(None);
        }
        let seq = self.next_seq;
        let next = self.next_seq.checked_add(1).ok_or(Errno::Eoverflow)?;
        let slot = self
            .slots
            .iter_mut()
            .find(|s| s.is_none())
            .ok_or(Errno::Enomem)?;
        *slot = Some(IpiRequest {
            seq,
            source_cpu,
            target_mask: targets,
            pending_mask: targets,
            function_tag,
        });
        self.next_seq = next;
        self.len = self.len.saturating_add(1);
        Ok(Some(seq))
    }

    /// Acknowledges all pending IPIs targeted at `cpu`, retiring any request whose pending mask
    /// reaches zero. Returns the number of requests acknowledged by `cpu`.
    pub fn ack_cpu(&mut self, cpu: usize) -> Result<usize, Errno> {
        if cpu >= MAX_CPUS {
            return Err(Errno::Einval);
        }
        let mut acked = 0usize;
        for slot in &mut self.slots {
            let Some(req) = slot.as_mut() else {
                continue;
            };
            if req.pending_mask.contains(cpu) {
                req.pending_mask.clear(cpu)?;
                acked = acked.saturating_add(1);
                if req.pending_mask.is_empty() {
                    *slot = None;
                    self.len = self.len.saturating_sub(1);
                }
            }
        }
        Ok(acked)
    }

    pub fn verify_invariants(&self) -> Result<(), Errno> {
        let mut live = 0usize;
        for req in self.slots.iter().flatten() {
            live = live.saturating_add(1);
            if req.source_cpu >= MAX_CPUS
                || req.seq == 0
                || req.seq >= self.next_seq
                || req.pending_mask.is_empty()
                || (req.pending_mask.0 & !req.target_mask.0) != 0
            {
                return Err(Errno::Einval);
            }
        }
        if live != self.len {
            return Err(Errno::Einval);
        }
        Ok(())
    }

    pub fn hash_state(&self, hasher: &mut DeterministicHasher) {
        hasher.write_u64(self.next_seq);
        hasher.write_u32(u32::try_from(self.len).unwrap_or(0));
        for req in self.slots.iter().flatten() {
            hasher.write_u64(req.seq);
            hasher.write_u32(u32::try_from(req.source_cpu).unwrap_or(0));
            hasher.write_u32(req.target_mask.0);
            hasher.write_u32(req.pending_mask.0);
            hasher.write_u32(req.function_tag);
        }
    }
}
