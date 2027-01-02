//! Searching transactions: by stable source and effect keys within scope and at the exact cut. Names shown in apps are only
//! a secondary match.

pub struct Transaction<'a> {
    pub source_key: &'a str,
    pub effect_key: &'a str,
    pub shown_name: &'a str,
    pub cut: u64,
}

pub fn search<'a>(rows: &'a [Transaction<'a>], text: &str, cut: u64) -> Vec<&'a str> {
    let in_cut = rows.iter().filter(|row| row.cut <= cut);
    let by_key: Vec<&str> = in_cut
        .clone()
        .filter(|row| row.source_key == text || row.effect_key == text)
        .map(|row| row.effect_key)
        .collect();
    if !by_key.is_empty() {
        return by_key;
    }
    in_cut
        .filter(|row| row.shown_name.contains(text))
        .map(|row| row.effect_key)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_come_before_names() {
        let rows = [
            Transaction {
                source_key: "inv-7",
                effect_key: "e-7",
                shown_name: "Rent inv-8",
                cut: 3,
            },
            Transaction {
                source_key: "inv-8",
                effect_key: "e-8",
                shown_name: "Rent",
                cut: 3,
            },
        ];
        assert_eq!(search(&rows, "inv-8", 5), vec!["e-8"]);
        assert_eq!(search(&rows, "Rent", 5).len(), 2);
        assert!(search(&rows, "inv-8", 2).is_empty());
    }
}
