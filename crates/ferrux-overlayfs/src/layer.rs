//! Fixed-capacity OverlayFS layer storage (`lower`, `upper`, `work`).
//!
//! Each layer stores normalized root-anchored paths with deterministic slot
//! ordering, inline byte storage for regular files, `trusted.overlay.opaque`
//! flags on directories, and Linux `c 0/0` whiteout tombstones.

use ferrux_types::{DeterministicHasher, Errno};

/// Maximum number of entries in a single OverlayFS layer.
pub const MAX_LAYER_ENTRIES: usize = 64;

/// Maximum canonical path length in bytes.
pub const MAX_PATH_LEN: usize = 64;

/// Maximum inline byte size of a regular file.
pub const MAX_FILE_BYTES: usize = 256;

/// POSIX file type bits for [`OverlayStat::mode`].
pub const S_IFCHR: u32 = 0o020_000;
pub const S_IFDIR: u32 = 0o040_000;
pub const S_IFREG: u32 = 0o100_000;
pub const S_IFLNK: u32 = 0o120_000;

/// OverlayFS entry payload.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    /// Directory node; `opaque` corresponds to `trusted.overlay.opaque = "y"`.
    Dir { opaque: bool },
    /// Regular file with inline fixed-capacity storage.
    Regular {
        data: [u8; MAX_FILE_BYTES],
        len: usize,
    },
    /// Symbolic link pointing to `target[..len]`.
    Symlink {
        target: [u8; MAX_PATH_LEN],
        len: usize,
    },
    /// Whiteout tombstone (Linux character device major 0 / minor 0).
    Whiteout,
}

/// Deterministic metadata snapshot returned by [`crate::OverlayFs::stat`].
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct OverlayStat {
    pub ino: u64,
    pub mode: u32,
    pub size: u64,
    pub rdev: u64,
    pub opaque: bool,
    pub is_whiteout: bool,
}

/// Single entry inside an [`OverlayLayer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerEntry {
    pub path: [u8; MAX_PATH_LEN],
    pub path_len: usize,
    pub mode: u16,
    pub ino: u64,
    pub kind: EntryKind,
}

impl LayerEntry {
    #[must_use]
    pub fn path_bytes(&self) -> &[u8] {
        self.path.get(..self.path_len).unwrap_or(&[])
    }

    #[must_use]
    pub fn to_stat(&self) -> OverlayStat {
        let perm = u32::from(self.mode & 0o777);
        match &self.kind {
            EntryKind::Dir { opaque } => OverlayStat {
                ino: self.ino,
                mode: S_IFDIR | perm,
                size: 0,
                rdev: 0,
                opaque: *opaque,
                is_whiteout: false,
            },
            EntryKind::Regular { len, .. } => OverlayStat {
                ino: self.ino,
                mode: S_IFREG | perm,
                size: u64::try_from(*len).unwrap_or(0),
                rdev: 0,
                opaque: false,
                is_whiteout: false,
            },
            EntryKind::Symlink { len, .. } => OverlayStat {
                ino: self.ino,
                mode: S_IFLNK | perm,
                size: u64::try_from(*len).unwrap_or(0),
                rdev: 0,
                opaque: false,
                is_whiteout: false,
            },
            EntryKind::Whiteout => OverlayStat {
                ino: self.ino,
                mode: S_IFCHR,
                size: 0,
                rdev: 0,
                opaque: false,
                is_whiteout: true,
            },
        }
    }
}

/// Canonical root-anchored normalized path buffer.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NormPath {
    pub buf: [u8; MAX_PATH_LEN],
    pub len: usize,
}

impl NormPath {
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.buf.get(..self.len).unwrap_or(&[])
    }
}

/// Normalizes an OverlayFS path, collapsing duplicate slashes, `.`, and `..`
/// (clamped at `/`), and rejecting empty paths or NUL bytes.
pub fn normalize_path(raw: &[u8]) -> Result<NormPath, Errno> {
    if raw.is_empty() || raw.contains(&0) {
        return Err(Errno::Einval);
    }
    let mut buf = [0u8; MAX_PATH_LEN];
    let mut len = 0usize;
    let mut idx = 0usize;

    while idx < raw.len() {
        while idx < raw.len() && raw.get(idx) == Some(&b'/') {
            idx = idx.saturating_add(1);
        }
        if idx >= raw.len() {
            break;
        }
        let start = idx;
        while idx < raw.len() && raw.get(idx) != Some(&b'/') {
            idx = idx.saturating_add(1);
        }
        let comp = raw.get(start..idx).unwrap_or(&[]);
        if comp.is_empty() || comp == b"." {
            continue;
        }
        if comp == b".." {
            if len > 0 {
                let slice = buf.get(..len).unwrap_or(&[]);
                let mut new_len = 0usize;
                for (i, &b) in slice.iter().enumerate() {
                    if b == b'/' {
                        new_len = i;
                    }
                }
                len = new_len;
            }
            continue;
        }
        let needed = len
            .checked_add(1)
            .and_then(|v| v.checked_add(comp.len()))
            .ok_or(Errno::Einval)?;
        if needed > MAX_PATH_LEN {
            return Err(Errno::Einval);
        }
        if let Some(slash) = buf.get_mut(len) {
            *slash = b'/';
        }
        let dst_start = len.saturating_add(1);
        if let Some(dst) = buf.get_mut(dst_start..needed) {
            dst.copy_from_slice(comp);
        } else {
            return Err(Errno::Einval);
        }
        len = needed;
    }

    if len == 0 {
        if let Some(slot) = buf.get_mut(0) {
            *slot = b'/';
        }
        len = 1;
    }

    Ok(NormPath { buf, len })
}

/// Returns the parent directory slice of a normalized root-anchored path.
#[must_use]
pub fn parent_dir(path: &[u8]) -> &[u8] {
    if path.is_empty() || path == b"/" {
        return b"/";
    }
    let mut last_slash = 0usize;
    for (i, &b) in path.iter().enumerate() {
        if b == b'/' {
            last_slash = i;
        }
    }
    if last_slash == 0 {
        b"/"
    } else {
        path.get(..last_slash).unwrap_or(b"/")
    }
}

/// Returns the final component (basename) of a normalized root-anchored path.
#[must_use]
pub fn base_name(path: &[u8]) -> &[u8] {
    if path.is_empty() || path == b"/" {
        return b"";
    }
    let mut last_slash = 0usize;
    for (i, &b) in path.iter().enumerate() {
        if b == b'/' {
            last_slash = i;
        }
    }
    path.get(last_slash.saturating_add(1)..).unwrap_or(&[])
}

/// Single fixed-capacity filesystem layer used for `lower`, `upper`, and `work`.
#[derive(Debug, Clone)]
pub struct OverlayLayer {
    entries: [Option<LayerEntry>; MAX_LAYER_ENTRIES],
    len: usize,
    next_ino: u64,
}

impl Default for OverlayLayer {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayLayer {
    /// Creates an empty layer containing only the root directory (`/`).
    #[must_use]
    pub fn new() -> Self {
        let mut layer = Self {
            entries: [const { None }; MAX_LAYER_ENTRIES],
            len: 0,
            next_ino: 1,
        };
        let _ = layer.put_dir(b"/", 0o755, false);
        layer
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Creates an empty staging layer (used for `work` directory) with no root entry.
    #[must_use]
    pub const fn empty_work() -> Self {
        Self {
            entries: [const { None }; MAX_LAYER_ENTRIES],
            len: 0,
            next_ino: 1,
        }
    }

    /// Finds an entry by normalized path.
    #[must_use]
    pub fn get(&self, path: &[u8]) -> Option<&LayerEntry> {
        self.entries
            .iter()
            .flatten()
            .find(|e| e.path_bytes() == path)
    }

    /// Finds a mutable entry by normalized path.
    pub fn get_mut(&mut self, path: &[u8]) -> Option<&mut LayerEntry> {
        self.entries
            .iter_mut()
            .flatten()
            .find(|e| e.path_bytes() == path)
    }

    /// Iterates over all live entries in canonical slot order.
    pub fn iter(&self) -> impl Iterator<Item = &LayerEntry> {
        self.entries.iter().flatten()
    }

    /// Inserts or replaces an entry at `path` with the provided `mode` and `kind`.
    pub fn upsert(&mut self, path: &[u8], mode: u16, kind: EntryKind) -> Result<u64, Errno> {
        let norm = normalize_path(path)?;
        let np = norm.as_bytes();
        if let Some(existing) = self.get_mut(np) {
            existing.mode = mode & 0o777;
            existing.kind = kind;
            return Ok(existing.ino);
        }
        let mut pbuf = [0u8; MAX_PATH_LEN];
        for (dst, &b) in pbuf.iter_mut().zip(np.iter()) {
            *dst = b;
        }
        let ino = self.next_ino;
        for slot in &mut self.entries {
            if slot.is_none() {
                *slot = Some(LayerEntry {
                    path: pbuf,
                    path_len: np.len(),
                    mode: mode & 0o777,
                    ino,
                    kind,
                });
                self.len = self.len.saturating_add(1);
                self.next_ino = self.next_ino.saturating_add(1);
                return Ok(ino);
            }
        }
        Err(Errno::Enospc)
    }

    /// Inserts or replaces a directory entry.
    pub fn put_dir(&mut self, path: &[u8], mode: u16, opaque: bool) -> Result<u64, Errno> {
        self.upsert(path, mode, EntryKind::Dir { opaque })
    }

    /// Inserts or replaces a regular file entry.
    pub fn put_file(&mut self, path: &[u8], mode: u16, content: &[u8]) -> Result<u64, Errno> {
        if content.len() > MAX_FILE_BYTES {
            return Err(Errno::Enospc);
        }
        let mut data = [0u8; MAX_FILE_BYTES];
        for (dst, &b) in data.iter_mut().zip(content.iter()) {
            *dst = b;
        }
        self.upsert(
            path,
            mode,
            EntryKind::Regular {
                data,
                len: content.len(),
            },
        )
    }

    /// Inserts or replaces a symbolic link entry.
    pub fn put_symlink(&mut self, path: &[u8], target: &[u8]) -> Result<u64, Errno> {
        if target.is_empty() || target.len() > MAX_PATH_LEN || target.contains(&0) {
            return Err(Errno::Einval);
        }
        let mut tbuf = [0u8; MAX_PATH_LEN];
        for (dst, &b) in tbuf.iter_mut().zip(target.iter()) {
            *dst = b;
        }
        self.upsert(
            path,
            0o777,
            EntryKind::Symlink {
                target: tbuf,
                len: target.len(),
            },
        )
    }

    /// Inserts or replaces a whiteout tombstone (`c 0/0`).
    pub fn put_whiteout(&mut self, path: &[u8]) -> Result<u64, Errno> {
        self.upsert(path, 0, EntryKind::Whiteout)
    }

    /// Removes the entry at `path` if present, returning the removed entry.
    pub fn remove(&mut self, path: &[u8]) -> Option<LayerEntry> {
        for slot in &mut self.entries {
            let matched = matches!(slot, Some(e) if e.path_bytes() == path);
            if matched {
                self.len = self.len.saturating_sub(1);
                return slot.take();
            }
        }
        None
    }

    /// Clears all entries in this layer (used to clean `work` staging after copy-up).
    pub fn clear(&mut self) {
        self.entries.fill(None);
        self.len = 0;
    }

    /// Validates per-layer structural invariants.
    pub fn verify_invariants(&self) -> Result<(), Errno> {
        let mut observed = 0usize;
        for (i, slot) in self.entries.iter().enumerate() {
            if let Some(entry) = slot {
                observed = observed.saturating_add(1);
                if entry.path_len == 0 || entry.path_len > MAX_PATH_LEN {
                    return Err(Errno::Einval);
                }
                let p = entry.path_bytes();
                if p.first() != Some(&b'/') {
                    return Err(Errno::Einval);
                }
                match &entry.kind {
                    EntryKind::Regular { len, .. } if *len > MAX_FILE_BYTES => {
                        return Err(Errno::Einval);
                    }
                    EntryKind::Symlink { len, .. } if *len == 0 || *len > MAX_PATH_LEN => {
                        return Err(Errno::Einval);
                    }
                    _ => {}
                }
                for other in self.entries.iter().skip(i.saturating_add(1)).flatten() {
                    if other.path_bytes() == p {
                        return Err(Errno::Einval);
                    }
                }
            }
        }
        if observed != self.len {
            return Err(Errno::Einval);
        }
        Ok(())
    }

    /// Folds layer contents into a `DeterministicHasher`.
    pub fn hash_into(&self, hasher: &mut DeterministicHasher) {
        hasher.write_u32(u32::try_from(self.len).unwrap_or(0));
        hasher.write_u64(self.next_ino);
        for (idx, slot) in self.entries.iter().enumerate() {
            if let Some(entry) = slot {
                hasher.write_u32(u32::try_from(idx).unwrap_or(0));
                hasher.write_bytes(entry.path_bytes());
                hasher.write_u32(u32::from(entry.mode));
                hasher.write_u64(entry.ino);
                match &entry.kind {
                    EntryKind::Dir { opaque } => {
                        hasher.write_u32(1);
                        hasher.write_u32(u32::from(*opaque));
                    }
                    EntryKind::Regular { data, len } => {
                        hasher.write_u32(2);
                        hasher.write_u32(u32::try_from(*len).unwrap_or(0));
                        if let Some(slice) = data.get(..*len) {
                            hasher.write_bytes(slice);
                        }
                    }
                    EntryKind::Symlink { target, len } => {
                        hasher.write_u32(3);
                        hasher.write_u32(u32::try_from(*len).unwrap_or(0));
                        if let Some(slice) = target.get(..*len) {
                            hasher.write_bytes(slice);
                        }
                    }
                    EntryKind::Whiteout => {
                        hasher.write_u32(4);
                    }
                }
            }
        }
    }
}
