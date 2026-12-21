# Ownership

This file owns the mod complete direct child facade contract within Trade/tariffs. Inputs: original transaction/line identity and external scoped evidence metadata; direct child contract identities `applicability.rs.md`, `assessment_references.rs.md`, `classification_mapping.rs.md`, `compound_duties.rs.md`, `effective_dates.rs.md`, `exemptions.rs.md`, `general_rates.rs.md`, `preferential_rates.rs.md`, `schedule_reference.rs.md`, `specific_duties.rs.md`, `suspensions.rs.md`, `tariff_rate_quotas.rs.md`. Return the typed record or reference projection with exact original transaction/record identity, source edition, and evidence completeness. No real authority action is specified.
Exact planned owner location: `rust/crates/domains/trade/src/tariffs/mod.rs`; master `rust/crates/domains/trade/TRADE-DESIGN.md:1221`.

# Does not own

This file does not own legal or customs decisions, actual clearance or release, licensing, sanctions screening or interpretation, eligibility decisions, tax or tariff calculation, actual communication or filing, commercial or financial execution, financial recognition or ledger posting. Compliance, Regulatory, Taxation, Accounting, Ledger and external competent authorities retain their existing authoritative responsibilities. No evasion, routing, trade facilitation procedure or operational action is provided.

# Invariants

- Expose only the enumerated direct owner contract surfaces; all tariffs authority, permission, tax, legal and operational decisions remain external, and this facade does not execute or infer any external effect.
- All supplied results and requests preserve original source ID, reviewed record revision, scope, exact effective date/version and supplied disposition. Unknown, provisional, incompatible and externally confirmed status remain distinct.
- Never infer official authority outcome, revenue, payment or posted effects from local request state or matching numeric labels.

# Integration

```text
Versioned Trade transaction/record and externally supplied authority evidence
    ↓
mod (complete direct child facade contract)
    ↓
Trade documentary review and applicable external owner evidence interface
```

Accept original transaction/line identity and external scoped evidence metadata; direct child contract identities `applicability.rs.md`, `assessment_references.rs.md`, `classification_mapping.rs.md`, `compound_duties.rs.md`, `effective_dates.rs.md`, `exemptions.rs.md`, `general_rates.rs.md`, `preferential_rates.rs.md`, `schedule_reference.rs.md`, `specific_duties.rs.md`, `suspensions.rs.md`, `tariff_rate_quotas.rs.md`; preserve supplied owner result reference intact, retain unresolved findings, and output a scoped evidence record only.

# Scalability

No semantic limit is imposed on mod evidence references. Process scoped by original transaction/line identity, document edition and interval with configurable resource policy, bounded pages and explicit partial results.

# Determinism

Pin reference versions, exact record identities, effective scope/time, authoritative source edition and supplied status. Canonically order references by their identity and version, not arrival or display label. Expose only the enumerated direct owner contract surfaces; all tariffs authority, permission, tax, legal and operational decisions remain external, and this facade does not execute or infer any external effect. Never reinterpret historical evidence under changed owner result.

# Resource safety

Future implementation uses Safe Rust only. Bound record buffer and reference traversal; cancellation retains explicit incomplete member list and original identities. Only minimal opaque owner references and scoped non-sensitive evidence; no credentials, sensitive goods detail, operations or unnecessary personal data.

# Errors

Return structured findings for absent/stale external result, incompatible source/line/scope/version/quantity basis, unknown referenced record, conflicting result or incomplete evidence. Never replace missing authority status with permission, success, zero duty or rejection. Preserve exact record/field identity without unrelated content.

# Serialization

Use versioned typed identities and statuses for original transaction/line identity and external scoped evidence metadata; direct child contract identities `applicability.rs.md`, `assessment_references.rs.md`, `classification_mapping.rs.md`, `compound_duties.rs.md`, `effective_dates.rs.md`, `exemptions.rs.md`, `general_rates.rs.md`, `preferential_rates.rs.md`, `schedule_reference.rs.md`, `specific_duties.rs.md`, `suspensions.rs.md`, `tariff_rate_quotas.rs.md`; retain Common exact quantity/unit and Money references without lossy conversions or arbitrary rounding. Preserve source revision, effective dates, completeness and opaque owner result references. Distinguish unknown/missing, explicitly invalid and confirmed values.

# Testing

Proposed case TR144-REG-1221 (NotRun): Each of the 12 exact named child contracts is present and scoped; any missing externally supplied result remains unknown, facade does not qualify actual permission or completion. Verify the invariant above using inert synthetic references and supplied statuses only. Repeat same original record identity/outcome in reversed input order and verify same documentary disposition; incompatible/missing owner evidence remains unresolved. No actual legal decision, submission, transaction, network operation or executable test has been performed.
