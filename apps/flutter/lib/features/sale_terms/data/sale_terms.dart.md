# sale_terms/data/sale_terms.dart

## As built, 2026-12-29

Reads every sale paid over time, reads one sale on a day as known on a day, and records terms or a revision of them through
`/accounting/sale-terms`. Fields left empty are not sent, so a revision keeps the earlier terms for them. Amounts are kept as the engine
wrote them; nothing is worked out here.
