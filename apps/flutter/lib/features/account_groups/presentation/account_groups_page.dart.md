# account_groups/presentation/account_groups_page.dart

## As built, 2026-12-28

The page "Groups of accounts". Each group is shown under the group above it with its total. Nothing is grouped until a person makes
a group or taps an account and picks its group.

| Rule | Where it is tested |
| --- | --- |
| Each group shows its total and its own accounts | "each group shows its total and its own accounts" in `apps/flutter/test/features/account_groups/account_groups_test.dart` |
| An account goes in the group a person picks | "an account goes in the group a person picks" in `apps/flutter/test/features/account_groups/account_groups_test.dart` |
| A new group is sent as typed, and a refusal is shown in the engine's words | "a new group is sent as typed and a refusal is shown" in `apps/flutter/test/features/account_groups/account_groups_test.dart` |
