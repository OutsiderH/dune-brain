#![feature(const_trait_impl, const_iter)]

// TODO refactor(p4): uniform error handling

macro_rules! debug_unreachable {
    ($($message:tt)+) => {{
        #[cfg(debug_assertions)]
        unreachable!($($message)+);

        #[cfg(not(debug_assertions))]
        unsafe {
            std::hint::unreachable_unchecked()
        }
    }};
}

pub(crate) mod analysis;
pub(crate) mod err;
pub(crate) mod game;
