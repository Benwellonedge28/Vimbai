//! Adding amounts in pages gives exactly the total of adding them all at once, whatever the page size, and keeps the inputs in order.

use vimbai_common::Money;

pub fn paged_total(amounts: &[(String, Money)], page: usize) -> (Money, Vec<&str>) {
    let mut total = Money::zero();
    let mut seen = Vec::with_capacity(amounts.len());
    for chunk in amounts.chunks(page.max(1)) {
        let part = Money::sum(chunk.iter().map(|(_, amount)| amount));
        total = total.plus(&part);
        seen.extend(chunk.iter().map(|(id, _)| id.as_str()));
    }
    (total, seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_page_or_many_gives_six_sixty_and_the_same_order() {
        let items: Vec<(String, Money)> = [("a", "1.10"), ("b", "2.20"), ("c", "3.30")]
            .iter()
            .map(|(id, text)| ((*id).to_owned(), Money::parse(text).unwrap()))
            .collect();
        let whole = paged_total(&items, 3);
        assert_eq!(whole.0, Money::parse("6.60").unwrap());
        assert_eq!(paged_total(&items, 1), whole);
        assert_eq!(paged_total(&items, 2), whole);
        assert_eq!(whole.1, vec!["a", "b", "c"]);
    }
}
