# Ownership

This file owns the proposed `drafting::collaboration::mod` Contracts boundary. Implement it at `src/drafting/collaboration/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../../CONTRACTS-DESIGN.md) at source line 836; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose immutable feedback and edit conflict resolution without granting merge authority. Submitted text and structured terms identify one immutable reviewed edition.

Reconciliation rule: Draft collaboration stores suggestions against their exact base revision, with an unresolved suggestion record retained after another edit. Explicit child contracts: `comment.rs`, `conflict_resolution.rs`, `review_reference.rs`, `suggestion.rs`.

# Integration

```text
current scoped working draft and proposed edit
   ↓
drafting::collaboration::mod
   ↓
Contracts draft review queue
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish EditConflict / DraftIncomplete. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `draft_id, parent_revision, owning_scope, content_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): Add synthetic suggestion S1 to draft revision A then edit to B; S1 stays linked to A without rewriting B.

See [C04](../../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c04). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
