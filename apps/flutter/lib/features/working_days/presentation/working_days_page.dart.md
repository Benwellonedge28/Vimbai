# presentation/working_days_page.dart

## As built, 2026-12-27

The page "Working days and holidays". Nothing is chosen beforehand.

| Rule | Where it is tested |
| --- | --- |
| A holiday can follow another calendar, and one that follows the moon is shown as expected | "a holiday of another calendar is expected" in `apps/flutter/test/features/working_days/working_days_test.dart` |
| No day is chosen beforehand | "no day is chosen beforehand" in `apps/flutter/test/features/working_days/working_days_test.dart` |
| Holidays are shown on the day they are kept, and can be taken away | "holidays are shown on the day they are kept and taken away" in `apps/flutter/test/features/working_days/working_days_test.dart` |
| A refusal is said in the engine's own words | "a refusal is said in the engine's own words" in `apps/flutter/test/features/working_days/working_days_test.dart` |
