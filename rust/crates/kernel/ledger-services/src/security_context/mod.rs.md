# Ownership

This file owns the Ledger Services `security_context/mod` contract for authorized financial service entry point. Its source destination, `rust/crates/kernel/ledger-services/src/security_context/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:1063](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L1063).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose defensive consumption of owner-issued authorization and redaction outputs; no local privilege grants.

Current authorization and redaction are enforced independently of historical validity.

**File-specific invariant:** Security-context facade retains opaque admitted owner review, scope, supplied redaction and record-coverage metadata without actual protected retrieval or permission issuance. Exact local direct child records: caller_reference.rs, authorised_scope.rs, access_evidence.rs, evidence_binding.rs, disclosure_scope.rs, field_visibility.rs, query_scope.rs, export_scope.rs, cross_book_scope.rs, historical_access.rs, privileged_access_reference.rs, redaction.rs, verification.rs. Direct owner-local child contracts: `access_evidence.rs.md`, `authorised_scope.rs.md`, `caller_reference.rs.md`, `cross_book_scope.rs.md`, `disclosure_scope.rs.md`, `evidence_binding.rs.md`, `export_scope.rs.md`, `field_visibility.rs.md`, `historical_access.rs.md`, `privileged_access_reference.rs.md`, `query_scope.rs.md`, `redaction.rs.md`, `verification.rs.md`.

# Integration

```text
current authoritative access decision and scoped evidence
   ↓
rust/crates/kernel/ledger-services/src/security_context/mod.rs
   ↓
authorized financial service entry point
```

Logical typed contract: ActorRef, ScopedResource, DecisionVersion, Visibility, ReadOrExportPurpose. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

[LS97-06 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, change the access decision before resumption and assert restricted references are not recoverable from results or diagnostics. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two synthetic context records share action description but differ resource edition and supplied review coverage; read model exposes metadata and distinct withheld/absent markers without data contents or decision.

Original acceptance trace: `LS97-06`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
