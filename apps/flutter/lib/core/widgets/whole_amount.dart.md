# whole_amount.dart

## As built, 2026-12-26

Gives an amount its place beside a label or at the end of a list line. The owner's rule is that every digit of an amount is shown, so a long
amount goes on to another line. It is never cut, faded, or written in thousands or millions.

Any amount shown in a `Row`, or as the `trailing` part of a list line, goes inside `WholeAmount`. In a paragraph of its own an amount already
wraps. `share` is the most of the screen's width it may take; a row with two amounts gives each less than half.

| Rule | Where it is tested, in `test/core/widgets/whole_amount_test.dart` |
| --- | --- |
| A forty-digit amount fits a small phone, in a row and at the end of a list line | `a long amount wraps in a row and at the end of a list line` |
| A short amount takes only its own room, at the right | `a short amount takes only its own room, at the right` |
| The journal entry page and the customer page show all of it | `a journal entry shows every digit of its lines and totals`, `a customer who owes a long amount is shown owing all of it` |
