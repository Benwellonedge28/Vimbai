# Ownership

This file owns the import module surface contract for Alerts `import`. The planned target `src/import/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2352.

Exact planned location: [pinned master](../../ALERTS-DESIGN.md) line 2352; design only, not implementation or execution evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `alert_history_export.rs`, `alert_history_import.rs`, `disclosure_binding.rs`, `evidence_export.rs`, `export_manifest.rs`, `export_receipt.rs`, `identity_conflict.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_validation.rs`, `provenance_validation.rs`, `rule_export.rs`, `rule_import.rs`, `schema_resolution.rs`, `statistics_export.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Imported alert records preserve original identity and revision even before independently observed reconciliation. Exact direct child contracts: `alert_history_import.rs`, `identity_conflict.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_validation.rs`, `provenance_validation.rs`, `rule_import.rs`, `schema_resolution.rs`.

# Integration

```text
approved rule and allowed evidence projection
   ↓
import module surface
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Imported A1 shares label with local A2; archive keeps separate IDs and pending reconciliation.

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
