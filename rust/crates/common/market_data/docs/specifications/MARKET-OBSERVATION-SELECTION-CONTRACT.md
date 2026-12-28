# Market Observation Selection Contract

Batch 45 — proposed design contract; not implemented or D4-qualified.

## Traceability
CO-18 / DA-33; OVL-050, OVL-052, OVL-066, OVL-105, OVL-151, OVL-200. Existing register identifiers retained. Repository baseline a8b5ac33941a5a008718c45c6771f0d78de503d3; original specialist design blob bae53cddb130fea9e866167b79fc828ba6ac73ac; opening sections inspected only.

## Inputs
Immutable observation ID, subject, quote kind, currency and unit references, source, observed/published/acquired times, revision lineage and selection policy. All references resolve against explicitly supplied immutable snapshots.

## Operation and output
Return selected observation with evidence or explicit ambiguity/unavailability. Filter by knowledge cutoff before applying versioned priority. Preserve conflicting quotes. Canonical result includes snapshot identifiers, policy edition, provenance and typed status. No network, database writes or implicit wall-clock access.

## Failure contract
Reject invalid pair orientation, nonpositive FX rate, missing required timestamps or incompatible units. No implicit zero, parity, freshness threshold or interpolation. Resource exhaustion returns explicit failure without partial authoritative results; caller supplies resource policy.

## Dependency and ownership
Currency and Units own identities; Calendar owns time; Financial Mathematics owns interpolation; Banking approval remains separate under ADR-012. No reverse dependency from root into specialist implementation. No new candidate file identifiers allocated by this supplement.

## Acceptance and verification
Test late correction, stale quote, equal-priority conflict, reciprocal direction, grade mismatch and input permutation. Verify canonical bytes across locales and supported platforms, checked resource bounds, and unchanged historical results after snapshot update. Tests are required, not executed.

## Migration gate
Inventory actual consumers, compare complete original specialist design, approve interface and dependency graph, then implement and run conformance tests before retiring any compatibility path.


## Batch 66 — Temporal and historical qualification

TC-02/07 require observation and publication cutoffs, deterministic tie-break and immutable revisions. Missing publication cannot be inferred.
