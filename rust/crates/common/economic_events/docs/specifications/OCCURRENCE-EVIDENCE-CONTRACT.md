# Occurrence Evidence Contract

Batch 47 — proposed supplemental design; not implementation evidence.

Repository opening inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3; blob 20cd9052b778ea455d540bd00769872ce47399e0. Full source design comparison pending. Governing specification: OCCURRENCE-SEMANTICS.md. Existing OVL/CO/DA/FC registers remain controlling.

Inputs: scoped occurrence ID, typed facts, source evidence, effective/observed/recorded times, optional contract and instrument references. Outputs: validated occurrence envelope, unresolved references and conflict evidence. No accounting decision or commitment receipt is generated.

Repeated identical canonical payload under the same scoped ID is a replay; different payload under that ID is a conflict. Equal amounts under distinct IDs are not duplicates. Corrections reference prior facts and preserve them; causal relations require evidence and reject cycles. Distinguish intended, observed and externally confirmed effects. A ledger receipt may be referenced but only its authoritative verifier can establish commitment. Missing references remain unresolved, not silently dropped. Transport ordering and durable deduplication belong to platform and storage respectively.

Candidate file responsibilities: existing occurrence identity and evidence owners validate envelopes; canonical encoding delegates root; graph checks use explicit budgets. No new event bus, journal or storage engine.

Acceptance: duplicate delivery; conflicting payload; late arrival; correction replay at two knowledge cutoffs; causal cycle; missing evidence; forged commitment assertion rejected by authoritative consumer; resource exhaustion leaves input intact.


## Batch 66 — Temporal and historical qualification

TC-08/11 preserve occurrence, effective and recorded time separately; corrections are new evidence and never rewrite ledger history.
