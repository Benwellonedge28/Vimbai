# src/security_contracts/scope_constraints.rs

## As built, 2027-01-01

Access is for the exact Book asked for. Permission in one Book never reaches another, and a grant to read does not grant a write.

| Rule | Where it is tested |
| --- | --- |
| A read grant in one book writes nowhere and reads nowhere else | `a_read_grant_in_one_book_writes_nowhere_and_reads_nowhere_else` in this file |

## The design

<!-- Scope Constraints owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `security_contracts/scope_constraints` contract for protected ledger predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/security_contracts/scope_constraints.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/security_contracts/scope_constraints.rs` at line 1421.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Reject cross-tenant and cross-Book use unless the precise requested access and linked effect scope are independently supported. A verified authorization input never proves durable effect or grants adjacent access.

# Integration

~~~text
current independently issued authorization and stored decision references
   ↓
Scope Constraints owner evidence
   ↓
protected ledger predicate caller
~~~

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

**Proposed; NotRun.** Given: An approval is valid for revision A, but protected posting carries revision B, and one linked Book is restricted. Expected: Refuse the changed input and suppress restricted references in diagnostics; approval or integrity evidence alone cannot establish durable effect. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
