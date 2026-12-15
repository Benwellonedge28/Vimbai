# Accounting contract

Accept any authorized caller, including sibling domains, through versioned commands, queries and events.

Commands carry scoped request and idempotency identifiers, fact revisions, evidence and policy context. Queries carry scope, effective time and snapshot requirements. Outcomes distinguish pending, rejected, committed and indeterminate. Events reference committed receipts and versioned schemas. Transport and consumer identity do not determine accounting treatment. Existing authoritative types and contracts take precedence over new definitions.


## Batch 002 contract extensions
All advanced capabilities use consumer-neutral authorized facts, pinned versions and typed outcomes. Simulations are non-posting. Certification binds to a specific statement snapshot. Missing upstream capabilities are explicit gaps, not permission to duplicate crates. See CAPABILITY-OWNERSHIP-REGISTER.md for acceptance mapping.


## Batch 003 contract extension
Project, product and all additional perspectives use generic scoped dimensions and the same treatment contract. Distributed decisions pin fact, policy and snapshot versions; only authoritative ledger receipts establish commitment. Partial and offline results disclose completeness and finality. No new consumer-specific engines or duplicated upstream services.


## Batch 004 — Universal domain conformance

All authorized existing, external and future producers use the same accounting semantics. The 20 profiles and seven cross-cutting specifications in `docs/universal_domains/` are design supplements: cross-cutting contracts are normative candidates; industry profiles are illustrative conformance examples, not separate engines or consumer allowlists. Unsupported treatments fail explicitly; resource limits are policy-governed. No new crate or upstream duplicate is authorized.


## Batch 019
Regulatory root and hyphenated Access Control location verified. See reconciliation/REGULATORY-ACCESS-AUTHORITY.md and UNIVERSAL-ACCOUNTING-INTERFACE-SPECIFICATION.md for binding boundary proposals and logical interfaces; actual upstream signatures remain unverified. No Common or Calculations source inspection or modification.
