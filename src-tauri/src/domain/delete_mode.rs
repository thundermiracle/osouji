use serde::Deserialize;

/// How an item is removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeleteMode {
    /// Move it to the Trash, where it can still be dragged back out.
    Trash,
    /// Delete it for good.
    Permanent,
}
