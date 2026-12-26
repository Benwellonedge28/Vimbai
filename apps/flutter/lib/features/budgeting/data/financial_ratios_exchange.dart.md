# What the app asks for the financial ratios

## As built, 2026-12-26

[financial_ratios_exchange.dart](financial_ratios_exchange.dart) makes the question for `ratio-analysis-ratios` from the balance sheet and the
income statement of a Book, and reads the answer.

| Rule | Where it is tested, in [financial_ratios_exchange_test.dart](../../../../test/features/budgeting/financial_ratios_exchange_test.dart) |
| --- | --- |
| Every digit of an amount is sent | `current accounts are known by their names, and every digit is sent` |
| Current accounts are known by their names: cash, bank, stock, what customers owe, what suppliers are owed. A loan is not one of them | the same test |
| When no account of a side is known, the figure is null and not zero | `a side with no known current account is not said to be zero` |
| A ratio that was not worked out stays unknown on the screen | `a ratio that was not worked out stays unknown` |

Until 2026-12-26 only accounts with the word "current" in their name counted, and the usual accounts do not have it. The current ratio of most
businesses was therefore zero.

**Known limit:** an account with an unusual name is not counted as current. The Book would have to say it for each account.
