# Economic Events — original closure review (Batch 87)

Status: proposed design reconciliation, not D4 or implementation. Fresh repository retrieval at a8b5ac33941a5a008718c45c6771f0d78de503d3, rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md, blob 20cd9052b778ea455d540bd00769872ce47399e0. Reviewed opening 14,000 characters; full clause comparison pending. Original embedded historical commit is c46b748b2e433428bcc80b7a6454d3401802418d, not current inspection commit. Earlier source findings on ids.rs and ledger.rs are historical evidence, not fresh consumer inspection.

## Ownership and interface closure proposals
Economic Events owns semantic occurrence envelopes, scoped identity, typed facts, relationships and provenance references. Contracts owns agreed terms; domains establish actual fact validity; Calendar owns validated time; Classification owns schemes; Money and Units own numeric semantics; Accounting owns recognition; Ledger Core owns authoritative commitment and journal integrity. Platform Events owns transport, subscriptions and delivery; storage owns durable deduplication; Security owns trust decisions. No event bus, journal, persistent store or posting engine in this foundation. Recognition, accrual and revaluation descriptions must distinguish actual observations from accounting decisions and model outputs. A correction is new evidence, not mutation or automatic reversal.

## Existing contract bindings (proposed, no new FC or edges)
EE-01 / FC-301 scoped occurrence identity; EE-02 / FC-305 versioned taxonomy; EE-03 / FC-299 typed resource facts; EE-04 / FC-308 occurrence and knowledge times; EE-05 / FC-303 causal/correction relationships; EE-06 / FC-297 provenance; EE-07 / FC-295 effect references. FC-476–478 retain specification, portable vectors and executable test obligations. All 18 candidate contracts remain pending individual prerequisite qualification. No original register status changes.

## Acceptance vectors (proposed, not executed)
| Case | Expected result |
|---|---|
| Same authority and occurrence ID, identical canonical payload | Replay, not a new occurrence |
| Same scoped ID, changed payload | Conflict; preserve both evidence references |
| Equal amounts, distinct occurrence IDs | Distinct occurrences |
| Missing amount versus explicit zero | Distinct typed facts |
| Nonmonetary delivery | Valid without invented money or journal |
| Late observation | Preserve effective time and recorded time separately |
| Correction after reporting cutoff | Earlier knowledge snapshot unchanged |
| Correlation without causal evidence | No causal inference |
| Causal cycle | Reject relationship |
| Forged ledger receipt | No commitment claim; authoritative verification required |
| Same occurrence affects two books | Separate recognition and authorised effects; no implied cross-book atomicity |
| Traversal budget exhausted | Explicit incomplete/error, no partial authoritative conclusion |

## Migration and verification
Legacy JSON amounts that default to zero must be quarantined or explicitly resolved; never silently reinterpret historical entries. Legacy process-local UUID-shaped IDs are not proof of distributed uniqueness. Preserve original identifiers with namespace and provenance, distinguish delivery ID, occurrence ID and posting idempotency key. Wire handles canonical decoding; storage and application coordinate atomic migration and retry. Existing source tests and all new vectors remain unexecuted. Full consumer inventory, package allocation, dependency admission and independent verification pending. Ledger Core documents unchanged.
