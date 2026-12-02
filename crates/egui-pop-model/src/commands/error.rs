//! A command's failure, structured: what failed in the user's words, why,
//! what to do, and the technical chain.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::notice::{Notice, Origin as NoticeOrigin};

/// Why a command failed, for people and for the record.
///
/// A handler that knows what to tell the user builds one
/// ([`CommandError::new`], then [`reason`](Self::reason),
/// [`hint`](Self::hint), [`details`](Self::details)); its `user` mark
/// says the headline is in the user's words. A bare text (`String`,
/// `&str`) or an error (`std::io::Error`, a boxed error, `anyhow`'s
/// through [`CommandError::from_error`]) converts to one whose headline
/// is that text and whose `user` mark is off: shown to the user, it gets
/// a generic headline ("Export did not work") and the text as its
/// details.
///
/// Its `Display` is the headline, then `: ` and the reason when there is
/// one: a `CommandError` made from a text displays that text unchanged,
/// so code that prints or compares the old `String` errors keeps working.
///
/// ```
/// use egui_pop_model::commands::CommandError;
///
/// let e = CommandError::from("connect: No route to host");
/// assert_eq!(e.to_string(), "connect: No route to host");
/// assert!(!e.user);
///
/// let e = CommandError::new("cloudy was not added")
///     .reason("The network found no route to it.")
///     .hint("Check that cloudy is on and on the same network.")
///     .details("connect 192.168.1.12:7443: No route to host (os error 113)");
/// assert!(e.user);
/// assert_eq!(e.to_string(), "cloudy was not added: The network found no route to it.");
/// ```
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommandError {
    /// What failed: in the user's words when `user`, else the technical
    /// text it was made from.
    pub headline: String,
    /// Why, in the user's words, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What the user can do about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// The technical chain (an error and its sources, one per line).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// Whether the headline is written for the user (`false`: a technical
    /// text, shown under a generic headline).
    #[serde(default)]
    pub user: bool,
}

/// A blank text is no text.
fn some(text: impl Into<String>) -> Option<String> {
    Some(text.into()).filter(|t| !t.trim().is_empty())
}

impl CommandError {
    /// A failure told in the user's words.
    pub fn new(headline: impl Into<String>) -> Self {
        Self {
            headline: headline.into(),
            user: true,
            ..Self::default()
        }
    }

    /// A technical failure (`user` off): the text as its headline.
    pub fn technical(text: impl Into<String>) -> Self {
        Self {
            headline: text.into(),
            user: false,
            ..Self::default()
        }
    }

    /// An error and its sources: its text as the (technical) headline,
    /// the whole chain, one per line, as the details.
    pub fn from_error(err: &(dyn std::error::Error + 'static)) -> Self {
        let mut chain = err.to_string();
        let mut source = err.source();
        while let Some(s) = source {
            chain.push('\n');
            chain.push_str(&s.to_string());
            source = s.source();
        }
        let mut e = Self::technical(err.to_string());
        if chain != e.headline {
            e.details = Some(chain);
        }
        e
    }

    /// Why (left out when blank).
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = some(reason);
        self
    }

    /// What to do (left out when blank).
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = some(hint);
        self
    }

    /// The technical chain (left out when blank).
    #[must_use]
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.details = some(details);
        self
    }

    /// The error notice it gives, from the user's own action: its
    /// headline, reason, hint and details when `user`; otherwise
    /// `generic` as the headline and the technical text (with its
    /// details) as the details.
    pub fn to_notice(&self, generic: impl Into<String>) -> Notice {
        let n = if self.user {
            let mut n = Notice::error(self.headline.clone());
            if let Some(r) = &self.reason {
                n = n.reason(r.clone());
            }
            if let Some(h) = &self.hint {
                n = n.hint(h.clone());
            }
            if let Some(d) = &self.details {
                n = n.details(d.clone());
            }
            n
        } else {
            let mut details = self.headline.clone();
            if let Some(d) = self.details.as_ref().filter(|d| **d != self.headline) {
                details.push('\n');
                details.push_str(d);
            }
            let mut n = Notice::error(generic).details(details);
            if let Some(r) = &self.reason {
                n = n.reason(r.clone());
            }
            if let Some(h) = &self.hint {
                n = n.hint(h.clone());
            }
            n
        };
        n.origin(NoticeOrigin::User)
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.headline)?;
        if let Some(r) = &self.reason {
            write!(f, ": {r}")?;
        }
        Ok(())
    }
}

impl From<String> for CommandError {
    fn from(text: String) -> Self {
        Self::technical(text)
    }
}

impl From<&str> for CommandError {
    fn from(text: &str) -> Self {
        Self::technical(text)
    }
}

impl From<&String> for CommandError {
    fn from(text: &String) -> Self {
        Self::technical(text.clone())
    }
}

impl From<std::io::Error> for CommandError {
    fn from(err: std::io::Error) -> Self {
        Self::from_error(&err)
    }
}

impl From<serde_json::Error> for CommandError {
    fn from(err: serde_json::Error) -> Self {
        Self::from_error(&err)
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for CommandError {
    /// A boxed error (`anyhow::Error` converts to one with `.into()`).
    fn from(err: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Self::from_error(&*err)
    }
}

impl From<Box<dyn std::error::Error>> for CommandError {
    fn from(err: Box<dyn std::error::Error>) -> Self {
        Self::from_error(&*err)
    }
}

impl From<CommandError> for String {
    /// Its `Display`: where a command's result is still a `String`.
    fn from(err: CommandError) -> Self {
        err.to_string()
    }
}
