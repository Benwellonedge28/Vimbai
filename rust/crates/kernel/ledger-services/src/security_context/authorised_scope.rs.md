<!-- Authorised Scope owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `security_context/authorised_scope` contract for authorized financial service entry point. The pinned owner design declares `src/security_context/authorised_scope.rs` at line 11174.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Carry exact permitted Books, operation, revision and constraints; expired scope must fail closed. Current authorization and redaction are enforced independently of historical validity.

# Integration

~~~text
current authoritative access decision and scoped evidence
   ↓
Authorised Scope owner evidence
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

**Proposed; NotRun.** Given: A reviewer may read a Book but lacks export permission and has lost access to a linked second Book before resuming. Expected: Refuse export and do not reveal second-Book identity through links, errors or logs. First-Book read remains subject to current scope. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-01

Built in `authorised_scope.rs`. Tested by `an_expired_scope_allows_nothing`. The ledger kernel's own types are reused rather than made again.
