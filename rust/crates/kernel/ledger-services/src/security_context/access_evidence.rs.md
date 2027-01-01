# Ownership

This file owns the Ledger Services `security_context/access_evidence` contract for authorized financial service entry point. Its source destination, `rust/crates/kernel/ledger-services/src/security_context/access_evidence.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:1066](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L1066).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind access decision to actor, action and scoped resource edition; a historic receipt is not current authorization.

Current authorization and redaction are enforced independently of historical validity.

**File-specific invariant:** Access evidence descriptor stores opaque supplied review pointer, original action and resource edition without granting permission or exposing data.

# Integration

```text
current authoritative access decision and scoped evidence
   ↓
rust/crates/kernel/ledger-services/src/security_context/access_evidence.rs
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

**File-specific proposed acceptance (NotRun):** Two hypothetical action-review rows share title but differ source edition and supplied review-pointer coverage. Reader returns metadata only and makes no decision.

Original acceptance trace: `LS97-06`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `access_evidence.rs`. The ledger kernel's own types are reused rather than made again.
