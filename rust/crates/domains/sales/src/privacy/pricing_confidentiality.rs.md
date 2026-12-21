<!-- Sales pricing confidentiality contract; planned design only, no implementation claimed. -->

# Ownership

This file owns pricing confidentiality for Sales `privacy`. Planned Rust target: `src/privacy/pricing_confidentiality.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Restrict negotiated prices to eligible parties and approved viewers; aggregate reports cannot disclose line by small-sample leakage

# Integration

~~~text
approved consent, retention and security classification policy
   ↓
Sales pricing confidentiality contract
   ↓
minimum authorized Sales disclosures
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by policy/consent edition and access decision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for purpose, recipient, scope/field mask, source and expiry. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Approval and privacy regression. Approve named order V1 then edit it to V2; stale consent cannot qualify. Revoke same actor before export continuation; no unauthorized record IDs, counts, fields or history through query, diagnostics or cache. Exercise the archived pricing confidentiality invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
