# src/security_contracts/disclosure_constraints.rs

## As built, 2027-01-01

What a reader may be shown of an entry, by what they may see: everything, its totals only, or nothing of its amounts. Whatever is held back is marked withheld, never shown as zero or empty.

| Rule | Where it is tested |
| --- | --- |
| A reader with totals only sees the total and the lines are withheld not zero | `a_reader_with_totals_only_sees_the_total_and_the_lines_are_withheld_not_zero` in this file |

## The design

<!-- Disclosure Constraints owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `security_contracts/disclosure_constraints` contract for protected ledger predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/security_contracts/disclosure_constraints.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/security_contracts/disclosure_constraints.rs` at line 1423.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Return safe reason and scope coverage while hiding unauthorized identifiers and raw private evidence. A verified authorization input never proves durable effect or grants adjacent access.

# Integration

~~~text
current independently issued authorization and stored decision references
   ↓
Disclosure Constraints owner evidence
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
