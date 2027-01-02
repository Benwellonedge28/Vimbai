//! The Book context every ledger operation runs in: the Book, its chart, the actor's scope and the accounting basis. No
//! Book profile gets special treatment here.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub book: String,
    pub chart: String,
    pub actor_scope: Vec<String>,
    pub basis: String,
}

pub fn bind(
    book: &str,
    chart: Option<&str>,
    actor_scope: &[&str],
    basis: Option<&str>,
) -> Result<Context, String> {
    if !actor_scope.contains(&book) {
        return Err(format!("The actor may not act in {book}."));
    }
    Ok(Context {
        book: book.into(),
        chart: chart.ok_or("The Book has no chart.")?.into(),
        actor_scope: actor_scope
            .iter()
            .map(|scope| (*scope).to_owned())
            .collect(),
        basis: basis.ok_or("The Book has no accounting basis.")?.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_of_the_context_is_needed() {
        assert!(bind("book-b", Some("chart-1"), &["book-b"], Some("accrual")).is_ok());
        assert!(bind("book-b", Some("chart-1"), &["book-c"], Some("accrual")).is_err());
        assert!(bind("book-b", None, &["book-b"], Some("accrual")).is_err());
    }
}
