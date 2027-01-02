//! A person's languages, in their order, matched to the ones held.

use crate::locales::{LocaleId, LocaleRegistry};
use crate::InternationalisationError;

/// The language chosen, and every step that led to it, so a person can see why they got it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Negotiated {
    pub locale: LocaleId,
    pub trace: Vec<String>,
}

/// The first language asked for that is held, or a shorter form of it (`fr-BE` gives `fr`). When none is held, the fallback the
/// caller names is used and the trace says so. With no fallback named, nothing is chosen: the system's own language is never used.
pub fn negotiate(
    asked: &[LocaleId],
    registry: &LocaleRegistry,
    fallback: Option<&LocaleId>,
) -> Result<Negotiated, InternationalisationError> {
    let mut trace = Vec::new();
    for one in asked {
        let mut tried = Some(one.clone());
        while let Some(tag) = tried {
            if registry.get(&tag).is_ok() {
                trace.push(if &tag == one {
                    format!("{one} is held")
                } else {
                    format!("{one} is not held; {tag} is")
                });
                return Ok(Negotiated { locale: tag, trace });
            }
            tried = tag.shorter();
        }
        trace.push(format!("{one} is not held"));
    }
    match fallback {
        Some(chosen) => {
            registry.get(chosen)?;
            trace.push(format!("none asked is held; the fallback {chosen} is used"));
            Ok(Negotiated {
                locale: chosen.clone(),
                trace,
            })
        }
        None => Err(InternationalisationError::UnknownLocale(
            asked
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        )),
    }
}
