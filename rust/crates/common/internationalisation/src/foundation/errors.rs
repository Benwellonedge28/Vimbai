//! What can go wrong.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InternationalisationError {
    /// Words that are not a language tag, a number or a message, with what they were meant to be.
    Unreadable { what: &'static str, said: String },
    /// A language that is not held, and no fallback was named for it.
    UnknownLocale(String),
    /// Languages that would fall back to themselves, in the order found.
    FallbackCycle(Vec<String>),
    /// Text that can be read more than one way, with each reading.
    Ambiguous { said: String, readings: Vec<String> },
    /// A message that is held in no language asked, nor in its fallbacks.
    MissingMessage(String),
    /// A message asked for a value that was not given. It is never shown as nothing or zero.
    MissingArgument { message: String, argument: String },
    /// A value of the wrong kind for its place in a message.
    WrongArgument {
        message: String,
        argument: String,
        wanted: &'static str,
    },
    /// A record that cannot be true, with why.
    Definition(String),
}

impl InternationalisationError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreadable { .. } => "internationalisation.unreadable",
            Self::UnknownLocale(_) => "internationalisation.unknown_locale",
            Self::FallbackCycle(_) => "internationalisation.fallback_cycle",
            Self::Ambiguous { .. } => "internationalisation.ambiguous",
            Self::MissingMessage(_) => "internationalisation.missing_message",
            Self::MissingArgument { .. } => "internationalisation.missing_argument",
            Self::WrongArgument { .. } => "internationalisation.wrong_argument",
            Self::Definition(_) => "internationalisation.definition",
        }
    }
}

impl fmt::Display for InternationalisationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { what, said } => write!(f, "{said:?} is not {what}"),
            Self::UnknownLocale(tag) => write!(
                f,
                "the language {tag} is not held, and no fallback was named for it"
            ),
            Self::FallbackCycle(path) => write!(
                f,
                "these languages fall back to themselves: {}",
                path.join(" → ")
            ),
            Self::Ambiguous { said, readings } => {
                write!(f, "{said:?} can be read as {}", readings.join(" or "))
            }
            Self::MissingMessage(id) => {
                write!(f, "the message {id} is held in none of the languages asked")
            }
            Self::MissingArgument { message, argument } => write!(
                f,
                "the message {message} needs {argument}, and it was not given"
            ),
            Self::WrongArgument {
                message,
                argument,
                wanted,
            } => {
                write!(f, "the message {message} needs {argument} to be {wanted}")
            }
            Self::Definition(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for InternationalisationError {}
