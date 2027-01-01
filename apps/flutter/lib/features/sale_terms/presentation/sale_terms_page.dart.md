# sale_terms/presentation/sale_terms_page.dart

## As built, 2027-01-01

Every word on this page, labels and sentences with parts alike, is said in the app's language through `context.say` and `context.sayWith`,
with French, Portuguese and Spanish held for each.

## As built, 2026-12-29

"Sales paid over time": the list of sales, a form for a new one, and one sale with each instalment, whether it is due, the totals due so
far and still to fall due, whose law governs it, a form to change the terms from a day with the choice of how the rest is reshaped (caught up, spread, or a new plan with its own instalments and first day), and every revision. Amounts are written in the
app's language with every digit the engine gave. The page says that what is due is not what was paid. Tested in
`test/features/sale_terms/sale_terms_test.dart`.
