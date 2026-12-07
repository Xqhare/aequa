use crate::XffValue;

/// A directional link between two nodes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphConnection {
    /// The index of the originating node.
    pub from: u32,
    /// The index of the target node.
    pub to: u32,
    pub metadata: XffValue,
}

impl GraphConnection {
    /// Creates a new `GraphConnection` with the given from/to nodes and metadata.
    ///
    /// # Example
    /// ```rust
    /// use aequa::{graph::GraphConnection, XffValue};
    /// let conn = GraphConnection::new(0, 1, XffValue::Null);
    /// ```
    #[must_use]
    pub fn new(from: u32, to: u32, metadata: XffValue) -> Self {
        Self { from, to, metadata }
    }
}
