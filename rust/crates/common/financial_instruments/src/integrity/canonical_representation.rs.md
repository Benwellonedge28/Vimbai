<!-- Financial_Instruments canonical representation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the canonical representation contract in Financial Instruments `integrity`. Planned Rust target: `src/integrity/canonical_representation.rs`. See pinned Financial Instruments design at source line 890. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use established approved serialization profile bound to exact edition; no new cryptographic primitive. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Authorized artifacts and approved verifier
   ↓
Financial_Instruments canonical representation contract
   ↓
Instrument artifact integrity results
~~~

# Scalability

No semantic limit is imposed on valid integrity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by approved source, exact field, wire profile and edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established safe parsers/verifiers with bounded resource policy. Minimize private metadata and avoid external execution.

# Errors

Use typed UnsupportedSchema / InvalidIdentifier / UnqualifiedSource / AuthorityMismatch outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `artifact_ref`, `digest_ref`, `signature_ref`, `canonical_profile`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Qualified reference vs syntax and legacy (NotRun).** A correctly shaped identifier with approved valid check digit but no qualifying registry assignment is structurally valid only. Replacing expected currency or class reference without changing visual values is unqualified. Import a legacy monthly loan as documented scope/terms; new nonmonthly profile requires actual qualified terms and does not alter old API behavior. Verify the canonical representation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
