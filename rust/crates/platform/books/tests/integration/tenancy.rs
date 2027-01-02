//! Tenancy's answer is matched on the whole tenant and Book ids, never on names that happen to agree.

use vimbai_books::contracts::tenancy_provider::{may_act, Membership, TenancyProvider};
use vimbai_books::contracts::Outcome;
use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::foundation::identity::BookId;

use crate::support::*;

struct AnswersFor(&'static str);

impl TenancyProvider for AnswersFor {
    fn membership(&self, _: &BookId, user: &str) -> Outcome<Membership> {
        Outcome::Qualified(Membership {
            book: book(self.0),
            institution: Some("Shop".into()),
            user: user.into(),
            role: "owner".into(),
            archived: false,
        })
    }
}

#[test]
fn an_answer_about_another_book_of_the_same_name_does_not_count() {
    assert!(may_act(
        &AnswersFor("shop-1"),
        &book("shop-1"),
        "u",
        &profile(BookTypeId::Company)
    ));
    assert!(!may_act(
        &AnswersFor("shop-2"),
        &book("shop-1"),
        "u",
        &profile(BookTypeId::Company)
    ));
}
