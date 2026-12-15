# Source-level reconciliation 066

Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575.

Evidence: facts.rs blob a695b39eb030e78d169dd4c7f938b6527d2e79a0, characters 24501–31000, next 31001. cashbook.rs blob 8e98c1e6add281662bbd5816cf65f3da6ed21677, 44001–46844, EOF. periods.rs blob 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3, 18001–20823, EOF. These excerpts contain tests, not executed results.

## Facts
Preserve explicit ambiguity refusal, account candidates, missing money-account refusal, and side-effect-free rehearsal. The borrowed rejection test documents a legacy limitation, not a universal invariant. Admit borrowing through evidence-backed recognition of cash and liability, without consumer-specific dispatch. Preserve settlement of existing receivables without duplicate revenue. Preview binds policy, scope, evidence and snapshot revisions; commitment revalidates through established execution path. A zero cash amount is invalid for the legacy cash command but zero-effect assessments are legitimate outcomes.

## Cashbook
Tests establish currency grouping, zero-based movement history, opposite variance signs and string query filters. Preserve currency grouping and query compatibility; label zero-based history cumulative movement, and expose actual balance separately using authoritative opening position. Do not sum unlike currencies. Explicitly distinguish actual-minus-expected variance from net cash movement. Date cutoff, posted evidence, complete pagination and snapshot consistency are mandatory. Ledger Services owns authoritative reads; Accounting owns financial interpretation.

## Periods
Tests preserve close/reopen/reclose history, mandatory reason and chronological order, and refusal without state change. Replace duplicate reopening refusal for equivalent operation retries with original outcome; conflicting requests require revision checks. Keep immutable decision evidence and trusted actor/time. Concurrent close and posting must serialize through established financial execution preconditions; no local independent lock authority. No mandatory close for reporting. Calendar semantics delegated to Common declared contracts only.

No Common or Calculations Rust read; no repository mutation. Adapter atomicity and caller migration remain unverified.
