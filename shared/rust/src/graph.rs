#[derive(Clone, Debug)]
pub struct Node<I: Copy, T: Copy> {
    pub id: I,
    pub edges: Vec<Edge<T>>,
}

impl<I: Copy, T: Copy> Node<I, T> {
    #[inline]
    #[must_use]
    pub const fn new(id: I, edges: Vec<Edge<T>>) -> Self {
        Self { id, edges }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Edge<T: Copy> {
    pub value: T,
    pub weight: i64,
}

impl<T: Copy> Edge<T> {
    #[inline]
    #[must_use]
    pub const fn new(value: T, weight: i64) -> Self {
        Self { value, weight }
    }
}
