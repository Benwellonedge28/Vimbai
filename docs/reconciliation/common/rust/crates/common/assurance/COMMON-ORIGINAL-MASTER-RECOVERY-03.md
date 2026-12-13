# Batch 252 — Original master recovery 03

Source: rust/crates/common/COMMON-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository read offset 27001, next_offset 36001, total 77963. Partial source review; not a verbatim recovery.

## Extracted requirements and proposed dispositions

| Source section | Requirement | Proposed freeze disposition |
|---|---|---|
| 7.3–7.5 | Distinguish scale, significant precision, exactness, tolerance, representability and resource budget | Separate typed contexts; no business-value ceilings; exact ratios and percentages; reject zero denominators; approximation carries method, tolerance and convergence evidence; no implicit Money conversion |
| 8 | Offline opaque identifiers; random, namespaced, operation, correlation, reference and digest concepts distinct | Reviewed entropy-backed generation when needed; deterministic namespace and canonical input; no clock-only uniqueness or authorization inference; persistence uniqueness outside Common |
| 9 | Checked versions and sequences; typed shared values | Explicit exhaustion and incompatible comparisons; no float versions, timestamp substitution, journal sequence allocation or consumer-specific ABAC decisions |
| 10 | Exact instants, durations, civil dates, offsets and intervals; supplied clock | Validate leap years and month lengths; checked arithmetic; distinguish clock failure from epoch; explicit effective dates; Calendar owns conventions, not duplicate date primitives |
| 11.1–11.4 | Reviewed streaming hash boundary; canonical digest representation; historical compatibility | Preserve digest values; algorithm and representation version; published vectors; no full-input copy requirement; Ledger Core retains commitment schema and verification authority |
| 11.5 (partial) | Authentication, passwords, signing-key lifecycle, tokens, key rotation, access, encrypted storage and incident response excluded | Keep outside Common; deployment-secret compatibility disposition awaits remaining source text |

## Proposed acceptance cases (not executed)

- Ratio 1/0 returns typed error; 5 percent converts exactly to 0.05; approximation cannot silently become Money.
- Same namespace and canonical input yield same deterministic identifier; entropy failure is explicit; no guarantee of collision impossibility.
- Sequence exhaustion returns error; incompatible typed values do not coerce; timestamp cannot stand in for sequence.
- Reject 31 February and 1900-02-29; accept 2000-02-29 under Gregorian rules; supplied clock produces reproducible results; epoch and clock failure differ.
- SHA-256 one-shot and arbitrary chunk partition results agree with published vectors; historical commitment bytes unchanged; no Ledger Core modification authorized.

## Controls

Consumer-independent interfaces; no new graph edges, canonical contract changes, implementation admission or Accounting/Ledger Core changes. Hash provider selection and exact signatures remain pending. All seven implementation gates remain open. Next source offset 36001. Cumulative inspected 36000/77963 characters (46.18%).
