# Ownership

This file owns the proposed `negotiation::mod` Contracts boundary. Implement it at `src/negotiation/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 944; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose negotiation workflow facts without activating signed commitments. Preserve outstanding or conflicted scope when partial agreement is recorded.

Reconciliation rule: A negotiation record stores an assent reference against a named term revision, not the entire draft. Explicit child contracts: `accepted_term.rs`, `authority_reference.rs`, `communication_reference.rs`, `concession.rs`, `conclusion.rs`, `confidentiality_reference.rs`, `counterproposal.rs`, `disputed_term.rs`, `evidence.rs`, `negotiation_deadline.rs`, `negotiation_round.rs`, `negotiation_session.rs`, `participant_reference.rs`, `proposal.rs`, `redline_reference.rs`, `unresolved_term.rs`.

# Integration

```text
verified negotiation participants and proposal facts
   ↓
negotiation::mod
   ↓
Contracts review candidate
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ConsentIncomplete / TermDisputed. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `session_id, participant_ref, term_edition, disposition`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): For terms T1 and T2, source assent R references T1 revision A; T2 retains pending metadata and revision B's T1 has no R.

See [C06](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c06). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
