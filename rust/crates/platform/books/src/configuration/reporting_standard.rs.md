# configuration/reporting_standard.rs

## As built, 2026-12-29

The accounting standard a Book reports under, from a day: a standard the register in `rust/crates/common/standards` holds, with a later
edition applied early when the Book says so, or the Book's own basis in its own words. A report names the edition that applies to the
financial year its last day falls in, and any later edition already issued. A Book that said nothing names no standard. Over HTTP at
`/accounting/reporting-standard`, and as `prepared_under` on the balance sheet and the income statement.

| Rule | Where it is tested |
| --- | --- |
| A Book that said nothing names no standard | `a_book_that_said_nothing_names_no_standard` in this file |
| A report names the edition of its year and the one coming | `a_report_names_the_edition_of_its_year_and_the_one_coming` in this file |
| A later edition applied early is said to be early | `a_later_edition_applied_early_is_said_to_be_early` in this file |
| A Book's own basis, and a change that leaves earlier days as they were | `a_book_may_name_its_own_basis_and_a_change_leaves_earlier_days_as_they_were` in this file |
| A standard or edition not held is refused | `a_standard_or_edition_not_held_is_refused` in this file |
| Reports carry it over HTTP, and another Book sees none of it | `a_book_names_its_standard_and_its_reports_carry_the_edition_of_their_year` in `rust/apps/api-server/tests/reporting_standard_http.rs` |
