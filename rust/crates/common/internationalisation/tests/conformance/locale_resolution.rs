use vimbai_internationalisation::locales::LocaleRegistry;
use vimbai_internationalisation::negotiation::negotiate;
use vimbai_internationalisation::InternationalisationError;

use crate::common::tag;

#[test]
fn a_language_asked_for_and_held_is_used_before_any_default() {
    let chosen = negotiate(
        &[tag("de"), tag("pt-PT")],
        &LocaleRegistry::bundled(),
        Some(&tag("en")),
    )
    .expect("a language");
    assert_eq!(chosen.locale, tag("pt-PT"));
    assert_eq!(chosen.trace, ["de is not held", "pt-PT is held"]);
}

#[test]
fn a_region_not_held_falls_to_its_language_and_says_so() {
    let chosen = negotiate(&[tag("fr-BE")], &LocaleRegistry::bundled(), None).expect("a language");
    assert_eq!(chosen.locale, tag("fr"));
    assert_eq!(chosen.trace, ["fr-BE is not held; fr is"]);
}

#[test]
fn nothing_held_uses_the_named_fallback_with_a_trace_and_with_none_named_nothing_is_chosen() {
    let held = LocaleRegistry::bundled();
    let chosen = negotiate(&[tag("de")], &held, Some(&tag("en"))).expect("a language");
    assert_eq!(
        chosen.trace.last().map(String::as_str),
        Some("none asked is held; the fallback en is used")
    );
    assert!(matches!(
        negotiate(&[tag("de")], &held, None),
        Err(InternationalisationError::UnknownLocale(_))
    ));
}
