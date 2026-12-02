/// See [`std::borrow::Borrow`]
trait Borrow<Borrowed: ?Sized> {
    /// See [`std::borrow::Borrow::borrow`]
    fn borrow(&self) -> &Borrowed;
}

/// See [`std::borrow::Borrow`] for `&T`
impl<T: ?Sized> Borrow<T> for &T {
    fn borrow(&self) -> &T {
        &**self
    }
}

/// See [`std::borrow::Borrow`] `<[T]>` for `[T; N]`
// Lean-only, like the `Concat` model that consumes it.
#[cfg(not(hax_backend_fstar))]
impl<T, const N: usize> Borrow<[T]> for [T; N] {
    fn borrow(&self) -> &[T] {
        rust_primitives::slice::array_as_slice(self)
    }
}

#[cfg(test)]
mod tests {
    use super::Borrow;

    #[test]
    fn test_borrow_shared() {
        let x: &[u8] = &[1, 2, 3];
        assert_eq!(
            Borrow::<[u8]>::borrow(&x),
            std::borrow::Borrow::<[u8]>::borrow(&x)
        );
    }

    #[cfg(not(hax_backend_fstar))]
    #[test]
    fn test_borrow_array() {
        let x: [u8; 3] = [1, 2, 3];
        assert_eq!(
            Borrow::<[u8]>::borrow(&x),
            std::borrow::Borrow::<[u8]>::borrow(&x)
        );
    }
}
