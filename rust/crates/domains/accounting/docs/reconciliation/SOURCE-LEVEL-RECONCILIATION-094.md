# Batch 094 — measure governance and public API preservation
Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575.
Evidence: measures.rs dc3b7145293f51943be5b280100db4183e46ec63 characters 20001–25000; progress.rs 2897593088cd6ecdf41b3c31551d45945e927a63 characters 20001–22329 (EOF); lib.rs 9ced1b51e9b70aa22997e1c3e1d716e12a691cce characters 1–5000.

## Decisions
- Measures: Read::Problem yields null and explanation, but Err aborts the whole list. Distinguish local definition failures from systemic snapshot or authorization failures; never suppress the latter. Return typed status and evidence per measure.
- Creation checks names against a 5000-row list before insertion; require atomic scoped uniqueness and revision-bound dependency validation. Preserve ASCII legacy aliases but permit internationalized labels and opaque stable identifiers. Missing units must be inferred only from a validated typed expression or rejected. No implicit money default. Extend sources and lifecycle states through validated contracts rather than consumer branches.
- Progress: tests require explicit reporting date, reject February 30 and backwards intervals, and support arbitrary windows. Preserve these through Common calendar design contracts. Existing gross-sales/tax-expense fixtures are historical, not universal accounting policy. Zero drafts is not proof of completeness. Preserve draft exclusion and explicit reporting scope.
- lib: preserve existing module exports and aliases while introducing neutral accounting commands and queries. No removal until caller inventory, compatibility fixtures and migration evidence are complete. Retain forbid(unsafe_code). No new consumer-specific dependency. Common and Calculations design-only; no upstream changes.

Next offsets: measures 25001; lib 5001. Progress EOF. No implementation or tests executed.
