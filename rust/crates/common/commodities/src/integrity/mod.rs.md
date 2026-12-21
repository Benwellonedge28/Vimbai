# Ownership

This file owns the integrity module surface contract for Commodities `integrity`. The planned target `src/integrity/mod.rs` appears in the [pinned master](../../COMMODITIES-DESIGN.md) at source line 1048.

Exact planned placement: [pinned master](../../COMMODITIES-DESIGN.md) at source line 1048; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. Edited local labels cannot change prior source definitions or imply availability. Expose only the applicable mapped interfaces: `canonical_representation.rs`, `digest_reference.rs`, `integrity_report.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`. Importing a module does not adopt a rule or change canonical records.

Reconciliation rule: Commodity integrity read surface preserves independently observed evidence grades and original descriptor edition without altering source records. Direct child contracts: `canonical_representation.rs`, `digest_reference.rs`, `integrity_report.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`.

# Integration

```text
frozen descriptor edition and scoped crosswalk
   ↓
integrity module surface
   ↓
read-only compatibility and migration review
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `HistoricalEditionUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `target_revision`, `as_of`, `raw_code`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two catalogue records have matching labels but external owner evidence missing for one; show distinct coverage and no overall verification claim.

Apply [K04](../../COMMODITIES-ACCEPTANCE-172.md#k04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
