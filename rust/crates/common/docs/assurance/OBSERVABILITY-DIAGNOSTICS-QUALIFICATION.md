# Observability and operational assurance qualification — Batch 71

Status: proposed design; no D4 claim. Scope: Common root and specialist foundations.

## Source evidence
Pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Freshly retrieved `src/document_money.rs` blob `fabb46fc940676e3b61a220314d82361ecbcc5a0` and `src/numbers.rs` blob `527a3822d8574b88cd0b90a815371336839bcd29`. `exchange_rate` maps unsupported JSON types and blank strings to absence, converts numbers through f64, interpolates supplied text into errors; `named_currency` conflates missing and invalid types. `round_dp` passes through nonfinite values and falls back to original value on parse failure; `money` fixes two decimals. These are static findings, not executed tests.

## Contracts

### OD-01 — Structured errors

Requirement: Stable code, category, retry disposition and safe field path; display text is not a protocol.

Acceptance: Malformed boolean rate returns InvalidType, not absence.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-02 — Diagnostic context

Requirement: Pass operation and correlation identifiers explicitly; no ambient tenant state.

Acceptance: Concurrent tenants never share diagnostic context.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-03 — Numerical warnings

Requirement: Return typed approximation, rounding and nonfinite status separately from values.

Acceptance: NaN cannot enter authoritative monetary output.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-04 — Provenance

Requirement: Attach reference edition, policy identifier and input digest to calculation evidence.

Acceptance: Replay with pinned inputs reproduces evidence.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-05 — Privacy

Requirement: Allowlist metadata; omit raw amounts, credentials and document contents by default.

Acceptance: Secret sentinel never appears in exported diagnostics.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-06 — Resource instrumentation

Requirement: Report bounded work units and budget exhaustion; Runtime owns measurement and scheduling.

Acceptance: Budget exhaustion returns typed failure without partial authoritative result.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-07 — Trace propagation

Requirement: Accept opaque correlation context; platform owns spans and exporters.

Acceptance: Partition merge preserves parent correlation without changing result.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-08 — Cardinality

Requirement: Bound diagnostic payload and metric labels by deployment policy; aggregate repeated events.

Acceptance: Million unique identifiers do not create million metric labels.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-09 — Failure isolation

Requirement: Diagnostic sink failure cannot change pure calculation results; mandatory audit evidence is enforced by caller.

Acceptance: Unavailable exporter does not change arithmetic; required evidence failure blocks caller commit.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-10 — Offline diagnostics

Requirement: Return local evidence without network dependency; platform owns durable queue and export.

Acceptance: Disconnected calculation produces same result and evidence schema.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-11 — Compatibility

Requirement: Map legacy strings at adapter boundary; preserve stable error codes across locale changes.

Acceptance: Old consumer receives compatible message while new consumer receives typed code.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

### OD-12 — Independent assurance

Requirement: Golden vectors, redaction tests, fault injection and deterministic evidence comparison.

Acceptance: Independent verifier rejects altered evidence and reports unsupported version.

Failure disposition: preserve typed failure or warning; never silently substitute a successful financial value. Evidence: versioned fixture, observed outcome, build identity and independent review.

## Proposed interface and ownership
Common returns typed diagnostic records alongside results, with stable codes, severity, safe field paths and optional evidence references. Proposed names are not existing exports. Common does not initialize loggers, export telemetry, persist audit trails, issue identity or commit ledger records. Runtime owns timing and execution instrumentation; monitoring owns collection; Security owns redaction policy and access; Wire owns legacy error translation; Ledger Core owns authoritative ledger evidence. Diagnostic records are not proof of posting.

## Specialist qualification

- currency: expose a typed diagnostic for unknown denomination and rate authority; test redaction and stable code; never invent a substitute value.
- units: expose a typed diagnostic for dimension mismatch; test redaction and stable code; never invent a substitute value.
- commodities: expose a typed diagnostic for unknown grade; test redaction and stable code; never invent a substitute value.
- jurisdiction: expose a typed diagnostic for conflicting authority; test redaction and stable code; never invent a substitute value.
- calendar: expose a typed diagnostic for invalid date; test redaction and stable code; never invent a substitute value.
- classification: expose a typed diagnostic for ambiguous mapping; test redaction and stable code; never invent a substitute value.
- standards: expose a typed diagnostic for unsupported edition; test redaction and stable code; never invent a substitute value.
- market_data: expose a typed diagnostic for stale observation; test redaction and stable code; never invent a substitute value.
- valuation: expose a typed diagnostic for model uncertainty; test redaction and stable code; never invent a substitute value.
- financial_math: expose a typed diagnostic for nonconvergence; test redaction and stable code; never invent a substitute value.
- actuarial: expose a typed diagnostic for missing mortality assumption; test redaction and stable code; never invent a substitute value.
- economic_events: expose a typed diagnostic for missing occurrence evidence; test redaction and stable code; never invent a substitute value.
- contracts: expose a typed diagnostic for ambiguous obligation; test redaction and stable code; never invent a substitute value.
- statistics: expose a typed diagnostic for insufficient sample; test redaction and stable code; never invent a substitute value.
- financial_instruments: expose a typed diagnostic for unsupported payoff; test redaction and stable code; never invent a substitute value.
- internationalisation: expose a typed diagnostic for unsupported locale; test redaction and stable code; never invent a substitute value.

## Migration and gates
Inventory consumers of String errors and f64 helpers; introduce checked interfaces alongside legacy exports; qualify adapter mapping, locale independence and redaction; migrate callers before retirement. No new FC identifiers or dependency edges admitted. Release requires executable tests and consumer evidence.
