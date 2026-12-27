# own_money_sheet.dart

## As built, 2026-12-27

Asks for a money that a group keeps among itself, such as vouchers or hours of work: its name, a short code, who keeps it, what it is and how it is divided.
Opened from `currencies_page.dart`.

| Rule | Where it is tested |
| --- | --- |
| Nothing is sent until everything is filled in, and the decimal places are chosen by the person | `apps/flutter/test/features/banking/currencies_test.dart` |
| The minutes in one unit are asked for only when it is hours of work | `apps/flutter/test/features/banking/currencies_test.dart` |

It adds no digital money. The engine decides whether the code is free and says why when it is not.
