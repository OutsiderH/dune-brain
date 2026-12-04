use std::alloc::AllocError;

use crate::analysis::AllocSingleHandle;

#[derive(Debug)]
pub(crate) struct BumpArena {
    words: Vec<u64>,
    cursor: usize,
}
#[allow(unsafe_code)]
impl BumpArena {
    pub(crate) fn new() -> Self {
        Self {
            words: Vec::new(),
            cursor: 0,
        }
    }
    pub(crate) fn alloc_single<T: Copy>(
        &mut self,
        value: T,
    ) -> Result<AllocSingleHandle<T>, AllocError> {
        debug_assert!(align_of::<T>() <= align_of::<u64>(), "over aligned");
        let offset = BumpArena::align_up(self.cursor, align_of::<T>());
        let end = offset + size_of::<T>();
        self.reserve(end)?;
        unsafe {
            let dst = (self.words.as_mut_ptr() as *mut u8).add(offset) as *mut T;
            std::ptr::write(dst, value);
        }
        self.cursor = end;
        todo!();
    }
    fn reserve(&mut self, needed_bytes: usize) -> Result<(), AllocError> {
        let needed_words = needed_bytes.div_ceil(size_of::<u64>());
        if needed_words <= self.words.len() {
            return Ok(());
        }
        self.words
            .try_reserve(needed_words - self.words.len())
            .map_err(|_| AllocError)
    }
    fn align_up(value: usize, align: usize) -> usize {
        (value + align - 1) & !(align - 1)
    }
}
