# economic_events/data/economic_events.dart

## As built, 2026-12-30

Reads the events as known on a day, with the events a correction replaced, each order's progress and the kinds to choose from, and
writes an event down, through `/accounting/economic-events`. Fields left empty are not sent, so a missing amount stays missing. Amounts
and quantities are kept as the engine wrote them.
