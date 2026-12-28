# Batch 164 — Legacy adapter and foundational validation prerequisites

Archive-based assessment; no fresh source retrieval. Historical source observations from earlier batches are not current HEAD evidence. All bindings remain open.

## FC-144 — temporal/clocks

Original: | FC-144 `src/clock.rs` | temporal/clocks → provider candidate: FC-141 src/temporal/clocks/mod.rs | None | Bind exact export of FC-141 `src/temporal/clocks/mod.rs`; prove temporal/clocks semantics with valid and invalid input; compile consumer with declared features. |

Clock adapter must distinguish unavailable wall time from epoch zero; monotonic time is process-local.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-145 — currency

Original: | FC-145 `src/currencies.rs` | currency → provider candidate: FC-167 src/currency/mod.rs | None | Bind exact export of FC-167 `src/currency/mod.rs`; prove currency semantics with valid and invalid input; compile consumer with declared features. |

Resolve currency and minor-unit policy by edition; unknown codes must not default to two decimals in strict APIs.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-146 — currency

Original: | FC-146 `src/iso_currencies.rs` | currency → provider candidate: FC-167 src/currency/mod.rs | None | Bind exact export of FC-167 `src/currency/mod.rs`; prove currency semantics with valid and invalid input; compile consumer with declared features. |

Preserve legacy ISO catalogue compatibility; registry owns authoritative edition and aliases.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-147 — temporal

Original: | FC-147 `src/dates.rs` | temporal → provider candidate: FC-142 src/temporal/mod.rs | None | Bind exact export of FC-142 `src/temporal/mod.rs`; prove temporal semantics with valid and invalid input; compile consumer with declared features. |

Validate instant and offset before conversion; preserve fractional seconds.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-147 — calendar

Original: | FC-147 `src/dates.rs` | calendar → provider candidate: FC-190 src/calendar/mod.rs | None | Bind exact export of FC-190 `src/calendar/mod.rs`; prove calendar semantics with valid and invalid input; compile consumer with declared features. |

Validate civil dates including leap years; do not substitute missing components.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-149 — currency

Original: | FC-149 `src/fx.rs` | currency → provider candidate: FC-167 src/currency/mod.rs | None | Bind exact export of FC-167 `src/currency/mod.rs`; prove currency semantics with valid and invalid input; compile consumer with declared features. |

Require directional positive rate and qualified currency identities; no fabricated parity.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-149 — monetary

Original: | FC-149 `src/fx.rs` | monetary → provider candidate: FC-125 src/monetary/mod.rs | None | Bind exact export of FC-125 `src/monetary/mod.rs`; prove monetary semantics with valid and invalid input; compile consumer with declared features. |

Use authoritative Money and explicit quantisation; preserve residual.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-152 — primitives

Original: | FC-152 `src/ledger.rs` | primitives → provider candidate: FC-136 src/primitives/mod.rs | None | Bind exact export of FC-136 `src/primitives/mod.rs`; prove primitives semantics with valid and invalid input; compile consumer with declared features. |

Legacy projection adapter uses scoped identifiers; missing party identity remains unresolved.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-152 — ledger-core external owner

Original: | FC-152 `src/ledger.rs` | ledger-core external owner → external boundary: Ledger Core; no Common import permitted | None | Require opaque typed evidence from Ledger Core through approved consumer boundary; prohibit Common-to-Ledger import. |

Accept opaque evidence through consumer boundary; no Common-to-Ledger import or authoritative posting.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-154 — validation

Original: | FC-154 `src/normal.rs` | validation → provider candidate: FC-143 src/validation/mod.rs | None | Bind exact export of FC-143 `src/validation/mod.rs`; prove validation semantics with valid and invalid input; compile consumer with declared features. |

Distinguish absent, malformed and valid payloads; do not replace missing text with empty text.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## FC-156 — All qualified direct modules

Original: | FC-156 `src/lib.rs` | All qualified direct modules → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for All qualified direct modules; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Root assembly only; preserve existing exports and qualify visibility and feature compatibility.

Acceptance: verify strict and legacy paths separately, reject invalid evidence, preserve historical compatibility, compile consumer and obtain owner approval. No dependency admission.

## Reference checks

27216 Python datetime assertions passed for fixed-offset round trips and fractional-second preservation. Same library, not Rust or named-zone/DST validation. Cumulative 162/312 individually assessed; all open.
