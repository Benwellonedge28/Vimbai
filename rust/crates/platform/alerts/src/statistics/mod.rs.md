# Ownership

This file owns the statistics module surface contract for Alerts `statistics`. The planned target `src/statistics/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1925.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `acknowledgement_statistics.rs`, `alert_counts.rs`, `alert_fatigue.rs`, `alert_noise.rs`, `assignment_statistics.rs`, `category_distribution.rs`, `duplicate_rate.rs`, `escalation_statistics.rs`, `evaluation_statistics.rs`, `false_positive_statistics.rs`, `lifecycle_distribution.rs`, `missed_condition_evidence.rs`, `occurrence_statistics.rs`, `quality_report.rs`, `recurrence_statistics.rs`, `resolution_statistics.rs`, `response_effectiveness.rs`, `rule_effectiveness.rs`, `severity_distribution.rs`, `stale_rule_detection.rs`, `statistics_freshness.rs`, `suppression_statistics.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Alert statistics report exact coverage and do not conflate missing records with zero occurrences.

# Integration

```text
approved rule and allowed evidence projection
   ↓
statistics module surface
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible statistics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A query with incomplete coverage reports incomplete, while fully covered empty observations report zero.

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
