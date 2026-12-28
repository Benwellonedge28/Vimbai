# presentation/repeating_entries_page.dart

## As built, 2026-12-27

The page "What comes back by itself". The form asks for one amount and two accounts; the engine takes entries with more lines as well.

| Rule | Where it is tested |
| --- | --- |
| The rent is sent as one balanced entry, and only when everything is said | "the rent is sent as one balanced entry" in `apps/flutter/test/features/repeating_entries/repeating_entries_test.dart` |
| One account cannot be both sides | "one account cannot be both sides" in `apps/flutter/test/features/repeating_entries/repeating_entries_test.dart` |
| Every digit is shown, and what is due can be posted | "every digit is shown, and what is due can be posted" in `apps/flutter/test/features/repeating_entries/repeating_entries_test.dart` |
| One is left out by its own day | "one is left out by its own day" in `apps/flutter/test/features/repeating_entries/repeating_entries_test.dart` |
| Stopping is asked first | "stopping is asked first" in `apps/flutter/test/features/repeating_entries/repeating_entries_test.dart` |
| A stopped one is still shown | "a stopped one is still shown" in `apps/flutter/test/features/repeating_entries/repeating_entries_test.dart` |
