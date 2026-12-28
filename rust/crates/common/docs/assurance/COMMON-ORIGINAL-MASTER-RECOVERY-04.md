# Batch 253 — original master recovery 04

Source: rust/crates/common/COMMON-DESIGN.md; repository Benwellonedge28/Vimbai; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository read offset 36001, limit 9000, next offset 45001, total 77963. This is extracted evidence, not a verbatim original or final approval.

## Reconciliation dispositions
- Deployment signing-secret helpers: preserve compatibility pending approved Runtime/Identity configuration relocation; no new secret management in Common.
- Canonical encoding: distinguish numerical equivalence from historical bytes; exact decimals, integers, identifiers, digests and timestamps. Wire owns transport schemas and protocol validation. Strict extraction distinguishes absent, null, incorrect type and malformed input; payload_text empty fallback remains legacy only.
- Accumulation: validated generic keys and signed movements, exact sum, deterministic order, incremental processing, typed invalid-input errors and mathematically valid partial merges. No debtor_id, creditor_id or transaction_type in new generic API. Domain semantics, ledger replay verification and persistence remain external. Preserve legacy facade until migration approved.
- Errors: structured invalid representation, missing, incompatible, arithmetic, precision, resource, temporal, unsupported and compatibility categories. Redact sensitive context; separate machine categories from translated messages. Foundational validation does not confer business authorization.
- Specialist designs retain detailed ownership; master defines boundaries, not duplicate specifications. Currency owns definitions, denominations, lifecycle and historical metadata, not Money or posting rate selection. Market Data owns observations; Banking owns approved Book rate records; Accounting owns recognition. Preserve ADR-012 and compatible fx.rs pending approved relocation.
- Units owns dimensions, conversion, compound units and quantities using shared arithmetic, not inventory or operations. Calendar owns systems, holidays, adjustment, recurrence descriptions and day-count; basic dates and durations remain root; no scheduling or period closure. Jurisdiction owns effective-dated identities, hierarchies and relationships, not legal enforcement; no country branches in unrelated modules. Classification owns schemes, hierarchies and crosswalks, not transaction classification decisions. Standards section begins with identifiers, editions, effective dates, references, applicability metadata and relationships; remaining text pending next read.

## Proposed acceptance cases (not executed)
Canonical equality of 1.0 and 1.00 does not authorize rewriting historical bytes; missing/null/empty/zero/type mismatch remain distinct; signed accumulation 100+60-40=120; compatible partition merge equals whole sum; invalid movement never becomes zero; machine error category independent of locale; currency reference revision does not select posting rate; no consumer registry or reverse dependency.

## Status
45000/77963 characters inspected cumulatively (57.72%); next offset 45001. No canonical contract edits, new dependency edges, source edits, Accounting or Ledger Core changes. All seven implementation gates remain open. Original full bytes, signatures, physical ownership and normative precedence remain pending.
