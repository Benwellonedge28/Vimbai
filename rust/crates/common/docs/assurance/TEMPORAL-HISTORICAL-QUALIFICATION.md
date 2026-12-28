# Temporal and historical correctness qualification

Batch 66 — proposed design, not implementation evidence. Extends TEMPORAL-REPLAY-CONTRACT, FI-03/04/07 and existing specialist contracts; no new Rust paths authorised.

## Source baseline
Previously inspected commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`: `clock.rs` returns floating seconds and defaults to zero on clock failure; `dates.rs` accepts day up to 31 without month-length validation and parses floating instants; `iso_currencies.rs` is a static code/name/minor-unit table. These are earlier inspection findings, not fresh source verification.

## Shared contract
Use exact instant representation with declared time scale, civil date and zone edition separately. Unknown timestamps are not zero. Distinguish effective validity from knowledge availability and recorded ordering. A query must specify effective interval and knowledge cutoff; equal instants require stable source identity or recorded sequence supplied by the owner. Half-open intervals avoid double inclusion at adjacent boundaries. Never compare local civil times as absolute instants without resolution.

## TC-01 — Effective and recorded time

**Owner:** Calendar supplies exact instants; persistence owns recorded sequence.

**Requirement:** Represent validity as [start,end); select by effective instant and recorded cutoff independently. Reject inverted intervals.

**Acceptance:** A correction effective Jan 1 recorded Feb 1 is absent from Jan 31 knowledge view but present in Feb 2 view.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-02 — Observation and publication

**Owner:** Market data owns observation metadata; calendar owns instant representation.

**Requirement:** Keep observation, publication and ingestion separate; unknown publication is explicit. Never infer publication from observation.

**Acceptance:** A quote observed at 10:00 and published 10:05 cannot enter a 10:03 knowledge view.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-03 — Currency history

**Owner:** Currency owns denomination editions; Common FX owns rate primitives.

**Requirement:** Pin currency identity, validity interval and redenomination ratio; do not infer conversion from reused code.

**Acceptance:** Historical amount retains its denomination after a code or minor-unit change.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-04 — Jurisdiction history

**Owner:** Jurisdiction owns authority claims; domains interpret law.

**Requirement:** Resolve authority and effective edition at requested date and knowledge cutoff; conflicting claims remain explicit.

**Acceptance:** A retroactive law published later yields different as-known and restated views.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-05 — Standards editions

**Owner:** Standards owns editions and adoption evidence; accounting owns recognition.

**Requirement:** Pin standard edition, jurisdiction adoption and policy choice; publication alone does not establish applicability.

**Acceptance:** Two jurisdictions adopting an edition on different dates resolve independently.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-06 — Calendars and zones

**Owner:** Calendar owns civil dates, conventions and zone editions; runtime supplies clock.

**Requirement:** Validate month lengths and leap years; require explicit fold/gap policy; no implicit host timezone.

**Acceptance:** Reject 2025-02-29; resolve repeated local time only with explicit offset/fold.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-07 — Market observations

**Owner:** Market data owns observations; valuation owns model selection.

**Requirement:** Filter by observation and availability cutoffs, then apply versioned source priority and deterministic tie-break.

**Acceptance:** A revised quote does not overwrite the original; replay selects original at earlier cutoff.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-08 — Backdated events

**Owner:** Economic events owns occurrence semantics; ledger services owns posting.

**Requirement:** Keep occurrence and effective dates distinct from recording order; never rewrite authoritative history.

**Acceptance:** Late invoice is represented as new evidence; earlier as-known view remains unchanged.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-09 — Deterministic replay

**Owner:** Each specialist owns its pure calculation; runtime orchestrates.

**Requirement:** Require immutable input manifest, algorithm version, numeric policy, reference digests and explicit evaluation instant.

**Acceptance:** Same manifest yields identical canonical exact output; approximations follow declared tolerance.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-10 — Offline consistency

**Owner:** Runtime and sync own connectivity and reconciliation; Common validates supplied references.

**Requirement:** Use pinned local editions; distinguish stale, missing and untrusted; no implicit network or wall-clock fallback.

**Acceptance:** Missing required holiday edition returns unavailable, not an assumed working day.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-11 — Evidence preservation

**Owner:** Reference owners publish immutable revisions; storage owns retention.

**Requirement:** Use content identity plus provenance and supersession links; detect digest mismatch before calculation.

**Acceptance:** Changed payload with same edition identifier fails integrity validation.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## TC-12 — Point-in-time reporting

**Owner:** Accounting and reporting own report semantics; ledger owns authoritative records.

**Requirement:** Pass effective interval, knowledge cutoff and pinned policies to consumers; distinguish provisional and restated results.

**Acceptance:** Hourly and yearly reports can be requested without closing a period; late evidence changes only eligible views.

**Failure:** Return typed invalid, ambiguous, unavailable or integrity failure as applicable; no silent substitution or authoritative mutation.

## Migration and release gates
Inventory existing clock/date/FX consumers; retain legacy adapters until exact instant and edition-aware contracts are qualified. Test boundary instants, negative epochs, leap dates, zone transitions, overlapping editions, retroactive changes, missing evidence and offline replay. Compare independent calendar and arithmetic oracles. Persist replay manifests through the owning storage service, not Common. Require consumer compilation and historical replay evidence before adoption. No new dependency edges admitted; OVL/FC closure remains pending.


## Batch 104 — Temporal and reference closure
22 existing FC contracts refined in `assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` (Common root). Strict date/instant separation, explicit clock failure and immutable as-known reference selection required. 148800 Python calendar reference comparisons passed; no Rust conformance or readiness promotion. No new admitted edges.
