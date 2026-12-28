use vimbai_internationalisation::locales::LocaleId;

#[test]
fn tags_are_read_in_their_usual_case_and_bad_ones_are_refused() {
    for (said, read) in [
        ("en", "en"),
        ("PT-br", "pt-BR"),
        ("sr_latn_rs", "sr-Latn-RS"),
        ("es-419", "es-419"),
    ] {
        assert_eq!(LocaleId::read(said).expect("a tag").to_string(), read);
    }
    for bad in ["", "e", "english", "en-", "en-US-US", "en-x-twain"] {
        assert!(LocaleId::read(bad).is_err(), "{bad}");
    }
}
