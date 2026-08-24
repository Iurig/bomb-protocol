//! Fixed-capacity vector, standing in for `std::vector` / `std::map`.
//!
//! The C++ protocol uses `std::map<MacAddress, WorkerModuleData>` and
//! `std::vector`, both heap-backed. Module counts here are bounded and small
//! (`MAX_MODULES` is 15), so a fixed array removes the allocator entirely --
//! which is what lets this crate stay `no_std` with no `alloc`.

pub struct FixedVec<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T: Copy, const N: usize> FixedVec<T, N> {
    pub const fn new() -> Self {
        Self { items: [None; N], len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.items = [None; N];
        self.len = 0;
    }

    /// Returns false when full.
    pub fn push(&mut self, item: T) -> bool {
        if self.len == N {
            return false;
        }
        self.items[self.len] = Some(item);
        self.len += 1;
        true
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.len {
            return None;
        }
        self.items[i].as_ref()
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        if i >= self.len {
            return None;
        }
        self.items[i].as_mut()
    }

    /// Removes by index, preserving order (mirrors erasing from a map/vector).
    pub fn remove(&mut self, i: usize) {
        if i >= self.len {
            return;
        }
        for j in i..self.len - 1 {
            self.items[j] = self.items[j + 1];
        }
        self.items[self.len - 1] = None;
        self.len -= 1;
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items[..self.len].iter().filter_map(|x| x.as_ref())
    }

    /// Removes and returns the first element, for use as a FIFO event queue.
    pub fn pop_front(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let first = self.items[0];
        self.remove(0);
        first
    }
}

impl<T: Copy, const N: usize> Default for FixedVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
