# Ownership

This file owns the instruments / equity module surface contract in Financial Instruments `instruments/equity`. Planned Rust target: `src/instruments/equity/mod.rs`. See pinned [Financial Instruments design](../../../FINANCIAL-INSTRUMENTS.md) at source line 491. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../FINANCIAL-INSTRUMENTS.md) at source line 491; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `convertible_share`, `cooperative_share`, `depositary_receipt`, `equity_instrument`, `multiple_vote_share`, `non_voting_share`, `ordinary_share`, `participating_share`, `partnership_interest`, `preference_share`, `private_equity`, `redeemable_share`, `restricted_share`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Voting and nonvoting class descriptors are not interchangeable regardless of nominal value. Explicit child contracts: `convertible_share.rs`, `cooperative_share.rs`, `depositary_receipt.rs`, `equity_instrument.rs`, `multiple_vote_share.rs`, `non_voting_share.rs`, `ordinary_share.rs`, `participating_share.rs`, `partnership_interest.rs`, `preference_share.rs`, `private_equity.rs`, `redeemable_share.rs`, `restricted_share.rs`.

# Integration

```text
Approved issuer terms and rights
   ↓
instruments / equity module surface
   ↓
Equity instrument descriptors
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid instruments/equity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `issuer_ref`, `class_ref`, `rights_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Two equal-valued class definitions differ in voting attribute; output both with their original attribute and no owner inference.

See [D142-C](../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-c) (NotRun). Hold display label constant and vary approved stable instrument and required term evidence. Assert no execution. Include one explicit violation of the file-level invariant and compare scoped outcomes.
