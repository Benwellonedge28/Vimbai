# Ownership

This file owns the zone reference external zone descriptor within Trade/free trade zones. Inputs: opaque zone identity, supplied authority/source edition, goods scope/time and result reference. Return the typed record or reference projection with exact original transaction/record identity, source edition, and evidence completeness. No real authority action is specified.
Exact planned owner location: `rust/crates/domains/trade/src/free_trade_zones/zone_reference.rs`; master `rust/crates/domains/trade/TRADE-DESIGN.md:1371`.

# Does not own

This file does not own legal or customs decisions, actual clearance or release, licensing, sanctions screening or interpretation, eligibility decisions, tax or tariff calculation, actual communication or filing, commercial or financial execution, financial recognition or ledger posting. Compliance, Regulatory, Taxation, Accounting, Ledger and external competent authorities retain their existing authoritative responsibilities. No evasion, routing, trade facilitation procedure or operational action is provided.

# Invariants

- zone label does not establish regulatory or preferential treatment; no zone selection or operating advice.
- All supplied results and requests preserve original source ID, reviewed record revision, scope, exact effective date/version and supplied disposition. Unknown, provisional, incompatible and externally confirmed status remain distinct.
- Never infer official authority outcome, revenue, payment or posted effects from local request state or matching numeric labels.

# Integration

```text
Versioned Trade transaction/record and externally supplied authority evidence
    ↓
zone reference (external zone descriptor)
    ↓
Trade documentary review and applicable external owner evidence interface
```

Accept opaque zone identity, supplied authority/source edition, goods scope/time and result reference; preserve supplied owner result reference intact, retain unresolved findings, and output a scoped evidence record only.

# Scalability

No semantic limit is imposed on zone reference evidence references. Process scoped by original transaction/line identity, document edition and interval with configurable resource policy, bounded pages and explicit partial results.

# Determinism

Pin reference versions, exact record identities, effective scope/time, authoritative source edition and supplied status. Canonically order references by their identity and version, not arrival or display label. zone label does not establish regulatory or preferential treatment; no zone selection or operating advice. Never reinterpret historical evidence under changed owner result.

# Resource safety

Future implementation uses Safe Rust only. Bound record buffer and reference traversal; cancellation retains explicit incomplete member list and original identities. Only minimal opaque owner references and scoped non-sensitive evidence; no credentials, sensitive goods detail, operations or unnecessary personal data.

# Errors

Return structured findings for absent/stale external result, incompatible source/line/scope/version/quantity basis, unknown referenced record, conflicting result or incomplete evidence. Never replace missing authority status with permission, success, zero duty or rejection. Preserve exact record/field identity without unrelated content.

# Serialization

Use versioned typed identities and statuses for opaque zone identity, supplied authority/source edition, goods scope/time and result reference; retain Common exact quantity/unit and Money references without lossy conversions or arbitrary rounding. Preserve source revision, effective dates, completeness and opaque owner result references. Distinguish unknown/missing, explicitly invalid and confirmed values.

# Testing

Proposed case TR144-REG-1371 (NotRun): same named zone from different external reference. Verify the invariant above using inert synthetic references and supplied statuses only. Repeat same original record identity/outcome in reversed input order and verify same documentary disposition; incompatible/missing owner evidence remains unresolved. No actual legal decision, submission, transaction, network operation or executable test has been performed.
