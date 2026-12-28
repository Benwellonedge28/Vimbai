# core/locale/locale_symbols.dart

## As built, 2026-12-28

`LocaleSymbols`, one language as the engine's register holds it, and `writeNumber` and `writeAmount`, which write an amount from exact text with
every digit, the way the engine does. Text that is not an exact number is refused, never shown as zero.

| Rule | Where it is tested |
| --- | --- |
| Every amount is written as the engine writes it | "every amount is written as the engine writes it" in `apps/flutter/test/core/locale/locale_symbols_test.dart` |
| A number that is not exact text is refused | "a number that is not exact text is refused, never shown as zero" in the same file |
