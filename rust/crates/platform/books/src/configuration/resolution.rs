//! Which settings apply at a given revision. A report shows a period with the settings of its revision; a later change
//! never rewrites how an earlier one was shown.

use serde_json::Value;

/// One saved revision of a Book's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingsRevision {
    pub revision: u32,
    pub settings: Value,
}

/// The settings in force at `revision`: the latest saved at or before it.
pub fn at(history: &[SettingsRevision], revision: u32) -> Option<&Value> {
    history
        .iter()
        .filter(|saved| saved.revision <= revision)
        .max_by_key(|saved| saved.revision)
        .map(|saved| &saved.settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_later_change_does_not_rewrite_an_earlier_view() {
        let history = [
            SettingsRevision {
                revision: 1,
                settings: json!({"language": "en"}),
            },
            SettingsRevision {
                revision: 4,
                settings: json!({"language": "fr"}),
            },
        ];
        assert_eq!(at(&history, 3), Some(&json!({"language": "en"})));
        assert_eq!(at(&history, 4), Some(&json!({"language": "fr"})));
        assert_eq!(at(&history, 0), None);
    }
}
