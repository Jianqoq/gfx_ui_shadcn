//! Ordered typed selection shared by native choice controls, independent of popup/input policy.
#[derive(Clone, Debug, PartialEq)]
pub enum Selection<T> {
    Single(Option<T>),
    Multiple(Vec<T>),
}
impl<T> Default for Selection<T> {
    fn default() -> Self {
        Self::Single(None)
    }
}
impl<T> Selection<T> {
    pub fn multiple(&self) -> bool {
        matches!(self, Self::Multiple(_))
    }
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Single(value) => value.is_none(),
            Self::Multiple(values) => values.is_empty(),
        }
    }
    pub fn values(&self) -> &[T] {
        match self {
            Self::Single(value) => value.as_slice(),
            Self::Multiple(values) => values,
        }
    }
}
