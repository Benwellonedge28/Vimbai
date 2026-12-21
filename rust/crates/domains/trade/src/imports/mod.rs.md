# Ownership

This file owns the planned Trade imports module composition over its exact direct child contracts. Owner master: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L737). The family scope is import observation lifecycle and source document refs. Only the listed companion interfaces participate; no runtime module activation or implementation is claimed.

# Does not own

This file does not redefine child interfaces, owner-domain records or shared exact types. Importer records, owner regulatory confirmations and receipt remain distinct; no actual customs determination. It does not route actual transactions, issue regulatory decisions, grant permissions or perform owner financial actions.

# Invariants

Expose the named child contract set without duplicate alternate roots: aggregate.rs, registration.rs, importer_requirements.rs, eligibility.rs, pre_import/mod.rs, arrival/mod.rs, clearance/mod.rs, completion/mod.rs. Each child keeps exact source type, revision and owner references. Parent qualification requires every independently required child result; a valid-shaped aggregate cannot replace missing child evidence.

# Integration

```text
versioned imports source references
   ↓
Trade imports module composition
   ↓
scoped child results and qualified aggregate evidence
```

Direct child contract references:

- [`rust/crates/domains/trade/src/imports/aggregate.rs.md`](aggregate.rs.md)
- [`rust/crates/domains/trade/src/imports/registration.rs.md`](registration.rs.md)
- [`rust/crates/domains/trade/src/imports/importer_requirements.rs.md`](importer_requirements.rs.md)
- [`rust/crates/domains/trade/src/imports/eligibility.rs.md`](eligibility.rs.md)
- [`rust/crates/domains/trade/src/imports/pre_import/mod.rs.md`](pre_import/mod.rs.md)
- [`rust/crates/domains/trade/src/imports/arrival/mod.rs.md`](arrival/mod.rs.md)
- [`rust/crates/domains/trade/src/imports/clearance/mod.rs.md`](clearance/mod.rs.md)
- [`rust/crates/domains/trade/src/imports/completion/mod.rs.md`](completion/mod.rs.md)

# Scalability

No semantic limit is imposed on eligible imports observations or child result collections. Bound operational work through configured budgets and retain explicit incomplete aggregate status rather than silently discard a child result.

# Determinism

Preserve the master-declared child identities and exact source scope, profile and revision. Same fixture and qualification evidence produces the same aggregate observation regardless of irrelevant result arrival order; semantic sequence is preserved.

# Resource safety

Implement later in safe Rust. Scope temporary fixture records and budget processing; cancellation releases unfinished work while preserving already qualified results. No live transactions or external operations are part of composition review.

# Errors

Return distinct outcomes for unavailable child, profile mismatch, incompatible record shape, incomplete evidence or exhausted resources. Missing required child evidence remains unresolved, not a successful empty child or substituted owner outcome.

# Serialization

Version imports composition profile, exact child identity and revision, result kind and owner evidence references. Keep typed amount, currency, unit and explicit presence independently; absent, invalid, explicit null and exact zero remain distinct when applicable.

# Testing

**Proposed; NotRun.** Family fixture: order 10 generic units, arrived 8, accepted 7. The explicit direct child set has 8 named references. Compare full set with variant missing `completion/mod.rs`; partial aggregate remains incomplete even if other results match. Require qualified owner outcome and matching revision for each applicable child; only documentary coverage is established here.
