<!-- Commodities classification evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification evidence contract for Commodities `provenance`. The planned target `src/provenance/classification_evidence.rs` appears in the pinned master at source line 1042.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Claimed origin or label is not independently verified certification, legal permission, value or current supply. Use document identifiers and statuses only. For classification evidence, preserve source and target identities and mapping edition. Exact, approximate, partial, ambiguous and unmapped results remain distinguishable.

# Integration

~~~text
qualified commodity document references and authorized observations
   ↓
Commodities classification evidence contract
   ↓
purchase, inventory or reporting review
~~~

# Scalability

No semantic limit is imposed on eligible classification evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CertificateUnverified`, `OriginAmbiguous`, `ClaimOutOfScope`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `issuer_ref`, `document_revision`, `origin_ref`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A supplier claims country of origin without independent evidence. Keep supplier claim tagged, never presenting it as verified certification. Verify the classification evidence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
