use std::collections::BTreeMap;

use vimbai_internationalisation::locales::LocaleRegistry;
use vimbai_internationalisation::messages::{render, Argument, MessageCatalogue};
use vimbai_internationalisation::InternationalisationError;

use crate::common::{figure, tag};

fn catalogue() -> MessageCatalogue {
    MessageCatalogue::build(
        &LocaleRegistry::bundled(),
        &[
            ("owed", "en", "{name} owes {amount}."),
            ("owed", "fr", "{name} doit {amount}."),
            ("owed", "pt", "{name} deve {amount}."),
            ("owed", "es", "{name} debe {amount}."),
            ("thanks", "en", "Thank you."),
        ],
    )
    .expect("a catalogue")
}

fn owed(amount: Option<&str>) -> BTreeMap<String, Argument> {
    let mut values = BTreeMap::from([("name".to_owned(), Argument::Text("Ana".to_owned()))]);
    if let Some(amount) = amount {
        values.insert(
            "amount".to_owned(),
            Argument::Amount {
                amount: figure(amount),
                currency: "EUR".to_owned(),
                places: 2,
            },
        );
    }
    values
}

#[test]
fn a_message_is_written_in_the_language_asked_with_the_amount_in_its_writing() {
    let held = LocaleRegistry::bundled();
    let french = render(
        &catalogue(),
        &held,
        "owed",
        &tag("fr-CA"),
        &owed(Some("1234.5")),
    )
    .expect("written");
    assert_eq!(french.text, "Ana doit 1\u{A0}234,50\u{A0}EUR.");
    assert_eq!(french.locale, tag("fr"));
    let thanks =
        render(&catalogue(), &held, "thanks", &tag("es"), &BTreeMap::new()).expect("written");
    assert!(thanks.fell_back && thanks.text == "Thank you.");
}

#[test]
fn a_missing_amount_stops_the_message_rather_than_showing_zero() {
    let missing = render(
        &catalogue(),
        &LocaleRegistry::bundled(),
        "owed",
        &tag("pt"),
        &owed(None),
    );
    assert!(
        matches!(missing, Err(InternationalisationError::MissingArgument { ref argument, .. }) if argument == "amount"),
        "{missing:?}"
    );
}

#[test]
fn a_translation_that_drops_or_invents_a_place_is_refused() {
    let held = LocaleRegistry::bundled();
    let dropped = MessageCatalogue::build(
        &held,
        &[
            ("owed", "en", "{name} owes {amount}."),
            ("owed", "es", "{name} debe."),
        ],
    );
    assert!(dropped.is_err());
    let unread = MessageCatalogue::build(&held, &[("owed", "en", "{name owes")]);
    assert!(unread.is_err());
    let unknown = MessageCatalogue::build(&held, &[("owed", "de", "{name} schuldet {amount}.")]);
    assert!(matches!(
        unknown,
        Err(InternationalisationError::UnknownLocale(_))
    ));
}
