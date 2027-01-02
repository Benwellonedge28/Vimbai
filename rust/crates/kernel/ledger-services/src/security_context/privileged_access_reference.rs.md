<!-- Privileged Access Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `security_context/privileged_access_reference` contract for authorized financial service entry point. The pinned owner design declares `src/security_context/privileged_access_reference.rs` at line 1074.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require operation-bound owner decision and exact current scope; never propagate privilege to adjacent operations. Current authorization and redaction are enforced independently of historical validity.

# Integration

~~~text
current authoritative access decision and scoped evidence
   ↓
Privileged Access Reference
   ↓
authorized financial service entry point
~~~

# Scalability

No semantic limit is imposed on eligible scoped security context work. Avoid copying unrestricted payloads; redact before logs and serialization and close work after revocation. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Avoid copying unrestricted payloads; redact before logs and serialization and close work after revocation. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Denied, ExpiredDecision, ScopeMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ActorRef, ScopedResource, DecisionVersion, Visibility, ReadOrExportPurpose. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: A reviewer may read a Book but lacks export permission and has lost access to a linked second Book before resuming. Expected: Refuse export and do not reveal second-Book identity through links, errors or logs. First-Book read remains subject to current scope. In this module, change the access decision before resumption and assert restricted references are not recoverable from results or diagnostics. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `privileged_access_reference.rs`. The ledger kernel's own types are reused rather than made again.
