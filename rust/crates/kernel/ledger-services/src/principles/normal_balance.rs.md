<!-- Normal Balance owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `principles/normal_balance` contract for authorized reference or journal preparer. The pinned owner design declares `src/principles/normal_balance.rs` at line 290.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Resolve known normal side under a declared rule; do not infer from current balance or silently default unknown type. Advisory templates and arithmetic validation do not imply approval, posting or settlement.

# Integration

~~~text
versioned authoritative policy, Core predicates and exact typed values
   ↓
Normal Balance owner evidence
   ↓
authorized reference or journal preparer
~~~

# Scalability

No semantic limit is imposed on eligible scoped principles work. Bound advisory expansion while preserving exact values; no automatic approval or effects. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound advisory expansion while preserving exact values; no automatic approval or effects. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedType, MissingParameter, AmbiguousSuggestion. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with RuleEdition, TypedDraft, ExactMoney, ValidationGrade, EvidenceReference. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: A template outputs balanced movements in exact Money but has an unresolved account classification and no authorized effect. Expected: Arithmetic validation may pass; return draft only. No approval, posting, or settlement proof is emitted. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-01

Built in `normal_balance.rs`. Tested by `an_unknown_type_has_no_side`. The ledger kernel's own types are reused rather than made again.
