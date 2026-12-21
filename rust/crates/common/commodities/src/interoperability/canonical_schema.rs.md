<!-- Commodities canonical schema contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the canonical schema contract for Commodities `interoperability`. The planned target `src/interoperability/canonical_schema.rs` appears in the pinned master at source line 1058.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. Edited local labels cannot change prior source definitions or imply availability. For canonical schema, bound the interoperability record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
frozen descriptor edition and scoped crosswalk
   ↓
Commodities canonical schema contract
   ↓
read-only compatibility and migration review
~~~

# Scalability

No semantic limit is imposed on eligible canonical schema work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `HistoricalEditionUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `target_revision`, `as_of`, `raw_code`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two imports have the same row counts but one commodity points to the wrong grade. Refuse qualified activation and preserve original metadata. Verify the canonical schema result tracks its own scoped evidence; an unavailable owner result stays unresolved.
