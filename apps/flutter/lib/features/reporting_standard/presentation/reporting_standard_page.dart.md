# reporting_standard/presentation/reporting_standard_page.dart

## As built, 2027-01-01

Every word on this page, labels and sentences with parts alike, is said in the app's language through `context.say` and `context.sayWith`,
with French, Portuguese and Spanish held for each.

## As built, 2026-12-29

The page "The standard you report under", and `PreparedUnderLine`, the line under the balance sheet and the income statement.

| Rule | Where it is tested |
| --- | --- |
| Nothing is chosen until a standard is tapped | "nothing is chosen until a standard is tapped" in `apps/flutter/test/features/reporting_standard/reporting_standard_test.dart` |
| A later edition already issued can be applied early | "a later edition already issued can be applied early" in the same file |
| A report shows the engine's words, or nothing it cannot read | "a report shows the engine's words, or nothing it cannot read" in the same file |
