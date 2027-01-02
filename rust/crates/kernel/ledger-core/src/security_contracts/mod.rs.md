# src/security_contracts/mod.rs

## As built, 2027-01-01

What the kernel takes from Security, as references only: who asked, and under which decision. The kernel authenticates and authorises nothing itself.

## The design

# Ownership

This file owns the Ledger Core `security_contracts/mod` contract for protected ledger predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/security_contracts/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1411](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1411).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose defensive bindings to independently issued authorization evidence, without deciding permissions.

A verified authorization input never proves durable effect or grants adjacent access.

**File-specific invariant:** Security contract facade stores typed owner-issued context, policy, source, review and outcome reference descriptors as independent evidence fields; import neither determines permission nor verifies credentials or issues effect. Exact local direct child records: actor_reference.rs, authorisation_binding.rs, policy_binding.rs, approval_binding.rs, transaction_binding.rs, source_binding.rs, signature_evidence.rs, key_reference.rs, evidence_freshness.rs, scope_constraints.rs, replay_constraints.rs, disclosure_constraints.rs, integrity_requirements.rs, commit_requirements.rs, verification.rs. Direct owner-local child contracts: `actor_reference.rs.md`, `approval_binding.rs.md`, `authorisation_binding.rs.md`, `commit_requirements.rs.md`, `disclosure_constraints.rs.md`, `evidence_freshness.rs.md`, `integrity_requirements.rs.md`, `key_reference.rs.md`, `policy_binding.rs.md`, `replay_constraints.rs.md`, `scope_constraints.rs.md`, `signature_evidence.rs.md`, `source_binding.rs.md`, `transaction_binding.rs.md`, `verification.rs.md`.

# Integration

```text
current independently issued authorization and stored decision references
   ↓
rust/crates/kernel/ledger-core/src/security_contracts/mod.rs
   ↓
protected ledger predicate caller
```

Logical typed contract: ActorRef, Scope, DecisionEdition, OperationIdentity, EvidenceRef. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped security contracts work. Use typed minimal evidence references and no credentials; redact before returning safe errors. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use typed minimal evidence references and no credentials; redact before returning safe errors. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for WrongScope, DecisionExpired, EvidenceMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ActorRef, Scope, DecisionEdition, OperationIdentity, EvidenceRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC99-05 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, revoke access or change approved content while keeping visible IDs the same. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two mock reviewed-operation dossiers share amount but different editions; one lacks owner receipt pointer, another has supplied match status but missing member evidence. Report independent evidence grades without acting.

Original acceptance trace: `LC99-05`. This is design qualification only; execution and owner acceptance remain NotRun.
