//! A profile's name, in the languages the app speaks, kept apart from its id: renaming or translating a profile never
//! changes what a Book is.

use crate::foundation::book_type::BookTypeId;

/// The name a profile goes by in a language, falling back to English for a language without its own word yet.
pub fn name(profile: BookTypeId, language: &str) -> &'static str {
    let names: [&'static str; 4] = match profile {
        BookTypeId::Personal => ["Personal", "Personnel", "Pessoal", "Personal"],
        BookTypeId::Household => ["Household", "Foyer", "Agregado familiar", "Hogar"],
        BookTypeId::Community => ["Community", "Communauté", "Comunidade", "Comunidad"],
        BookTypeId::Hustle => [
            "Side hustle",
            "Petite activité",
            "Biscate",
            "Negocio paralelo",
        ],
        BookTypeId::SoleTrader => [
            "Sole trader",
            "Entrepreneur individuel",
            "Empresário em nome individual",
            "Autónomo",
        ],
        BookTypeId::Company => ["Company", "Société", "Empresa", "Empresa"],
    };
    match language.split(['-', '_']).next().unwrap_or_default() {
        "fr" => names[1],
        "pt" => names[2],
        "es" => names[3],
        _ => names[0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_and_household_keep_their_ids_whatever_they_are_called() {
        assert_eq!(name(BookTypeId::Household, "fr-FR"), "Foyer");
        assert_eq!(name(BookTypeId::Household, "sn"), "Household");
        assert_ne!(BookTypeId::Personal.id(), BookTypeId::Household.id());
        assert_ne!(name(BookTypeId::Personal, "en"), BookTypeId::Personal.id());
    }
}
