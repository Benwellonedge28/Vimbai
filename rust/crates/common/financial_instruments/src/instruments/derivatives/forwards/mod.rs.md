# Ownership

This file owns the instruments / derivatives / forwards module surface contract in Financial Instruments `instruments/derivatives/forwards`. Planned Rust target: `src/instruments/derivatives/forwards/mod.rs`. See pinned [Financial Instruments design](../../../../FINANCIAL-INSTRUMENTS.md) at source line 537. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../../FINANCIAL-INSTRUMENTS.md) at source line 537; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `commodity`, `contract`, `foreign_exchange`, `non_deliverable`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Keep underlying category and non-deliverable reference terms distinct without performing settlement. Explicit child contracts: `commodity.rs`, `contract.rs`, `foreign_exchange.rs`, `non_deliverable.rs`.

# Integration

```text
Approved forward contracts
   ↓
instruments / derivatives / forwards module surface
   ↓
Forward instrument descriptors
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid instruments/derivatives/forwards records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `underlying_ref`, `legs`, `term_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Two synthetic forward records share a label but one names a non-deliverable variant; verify both types remain visible without cash results.

See [D142-C](../../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-c) (NotRun). Hold display label constant and vary approved stable instrument and required term evidence. Assert no execution. Include one explicit violation of the file-level invariant and compare scoped outcomes.
