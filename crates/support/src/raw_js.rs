use std::fmt::{self, Display};

/// A JavaScript expression to put into a page as it is, without JSON-encoding it. Use it where
/// a setting would otherwise treat text as a string, such as an input mask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawJs(String);

impl RawJs {
    pub fn make(js: impl Into<String>) -> Self {
        Self(js.into())
    }
}

impl Display for RawJs {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
