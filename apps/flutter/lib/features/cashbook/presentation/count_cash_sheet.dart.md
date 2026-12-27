# File companion: count_cash_sheet.dart

## As built, 2026-12-27

Counting the notes and coins of a cash box or till. It opens from the check of a cash account in `reconcile_sheet.dart` and gives back one total.

| Rule | Where it is tested |
| --- | --- |
| The total is worked out in exact decimals | `apps/flutter/test/features/cashbook/reconcile_test.dart` |
| Cash that is not in the engine's list has a line of its own; what is typed there and is no figure is said, and then there is no total to use | `apps/flutter/test/features/cashbook/reconcile_test.dart` |

The counts themselves are not kept, only the total that is recorded with the check.

[Adjacent design](../../../../FLUTTER-DESIGN.md).
