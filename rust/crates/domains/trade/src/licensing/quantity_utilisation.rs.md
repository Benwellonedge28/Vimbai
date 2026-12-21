# Ownership

This file owns the quantity utilisation licence quantity evidence projection within Trade/licensing. Inputs: licence ID, goods line and original use-event ID, stated quantity/unit, interval and supplied external utilisation disposition. Return the typed record or reference projection with exact original transaction/record identity, source edition, and evidence completeness. No real authority action is specified.
Exact planned owner location: `rust/crates/domains/trade/src/licensing/quantity_utilisation.rs`; master `rust/crates/domains/trade/TRADE-DESIGN.md:1323`.

# Does not own

This file does not own legal or customs decisions, actual clearance or release, licensing, sanctions screening or interpretation, eligibility decisions, tax or tariff calculation, actual communication or filing, commercial or financial execution, financial recognition or ledger posting. Compliance, Regulatory, Taxation, Accounting, Ledger and external competent authorities retain their existing authoritative responsibilities. No evasion, routing, trade facilitation procedure or operational action is provided.

# Invariants

- no allocation, utilisation action or remaining-authorisation computation; preserve supplied reference/units.
- All supplied results and requests preserve original source ID, reviewed record revision, scope, exact effective date/version and supplied disposition. Unknown, provisional, incompatible and externally confirmed status remain distinct.
- Never infer official authority outcome, revenue, payment or posted effects from local request state or matching numeric labels.

# Integration

```text
Versioned Trade transaction/record and externally supplied authority evidence
    ↓
quantity utilisation (licence quantity evidence projection)
    ↓
Trade documentary review and applicable external owner evidence interface
```

Accept licence ID, goods line and original use-event ID, stated quantity/unit, interval and supplied external utilisation disposition; preserve supplied owner result reference intact, retain unresolved findings, and output a scoped evidence record only.

# Scalability

No semantic limit is imposed on quantity utilisation evidence references. Process scoped by original transaction/line identity, document edition and interval with configurable resource policy, bounded pages and explicit partial results.

# Determinism

Pin reference versions, exact record identities, effective scope/time, authoritative source edition and supplied status. Canonically order references by their identity and version, not arrival or display label. no allocation, utilisation action or remaining-authorisation computation; preserve supplied reference/units. Never reinterpret historical evidence under changed owner result.

# Resource safety

Future implementation uses Safe Rust only. Bound record buffer and reference traversal; cancellation retains explicit incomplete member list and original identities. Only minimal opaque owner references and scoped non-sensitive evidence; no credentials, sensitive goods detail, operations or unnecessary personal data.

# Errors

Return structured findings for absent/stale external result, incompatible source/line/scope/version/quantity basis, unknown referenced record, conflicting result or incomplete evidence. Never replace missing authority status with permission, success, zero duty or rejection. Preserve exact record/field identity without unrelated content.

# Serialization

Use versioned typed identities and statuses for licence ID, goods line and original use-event ID, stated quantity/unit, interval and supplied external utilisation disposition; retain Common exact quantity/unit and Money references without lossy conversions or arbitrary rounding. Preserve source revision, effective dates, completeness and opaque owner result references. Distinguish unknown/missing, explicitly invalid and confirmed values.

# Testing

Proposed case TR144-REG-1323 (NotRun): same original utilisation event observed twice must not be two result identities. Verify the invariant above using inert synthetic references and supplied statuses only. Repeat same original record identity/outcome in reversed input order and verify same documentary disposition; incompatible/missing owner evidence remains unresolved. No actual legal decision, submission, transaction, network operation or executable test has been performed.
