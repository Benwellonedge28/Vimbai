# currency_chooser.dart

## As built, 2026-12-27

A list of currencies with a search box. The caller decides which are offered and gets back the one that was tapped. Used by `currencies_page.dart` and by the page for a new Book.

| Rule | Where it is tested |
| --- | --- |
| A currency is found by its code, its sign, one of its names or a country that uses it | `apps/flutter/test/features/banking/currencies_test.dart` |

Tested through both: `test/features/banking/currencies_test.dart` and `test/features/books/create_book_money_test.dart`.
