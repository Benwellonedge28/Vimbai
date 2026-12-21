# Ownership

This file owns the proposed `rights::exercise_requirements` Contracts boundary. Implement it at `src/rights/exercise_requirements.rs` after the corresponding qualified gates are available.

Exact repository placement verified against [pinned master](../../CONTRACTS-DESIGN.md) line 1142 for `rust/crates/domains/contracts/src/rights/exercise_requirements.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Evaluate authority, conditions and windows without triggering performance automatically. Record exercise and disposition without authorizing unrelated rights or payouts.

Reconciliation rule: Right-exercise requirement descriptor retains original agreement edition and stated requirement reference, not decision whether exercise is permitted.

# Integration

```text
governing terms and qualified holder evidence
   ↓
rights::exercise_requirements
   ↓
Contracts rights assessment
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish RightUnavailable / Unauthorized. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `right_id, holder_ref, effective_interval, condition_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic requirement records share text label and differ clause IDs; reader returns distinct edition references, no right exercised or legal decision.

Case trace: [c08](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c08).

See [C08](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c08). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
