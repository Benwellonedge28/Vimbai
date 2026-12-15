# Migration gates 123
Unexecuted acceptance scenarios:
1. Missing book currency yields explicit failure, not USD.
2. Conversion preserves original amount, rate provenance and rounding.
3. Ageing respects historical cutoff and configurable buckets.
4. Cash flow excludes internal transfers from external flows and distinguishes forecast from actual.
5. Trading account definitions support arbitrary authorized entities.
6. Search enforces scope and stable pagination without fixed business limits.
7. Progress distinguishes unavailable evidence from zero.
8. Suspense correction binds original and intended effects, validates through Ledger Core, and resolves durable receipt before claiming success.
Common and Calculations design contracts only; no upstream implementation inspection or changes. Preserve compatibility until caller and executable tests pass.
