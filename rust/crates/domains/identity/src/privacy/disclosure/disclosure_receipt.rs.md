> **Do not create this Rust file.** It comes from the earlier identity design. [`privacy/disclosure/disclosure_result.rs`](disclosure_result.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed domain identity reference interface of `disclosure_receipt` at `src/privacy/disclosure/disclosure_receipt.rs`. Exact architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4367; pinned master verified against f92f21c. DisclosureReceiptReference {request_ref, scope_ref, owner_result_ref?, reported_receipt_state}

# Does not own

No actual identity records, personal attributes or identifiers, credentials, evidence contents, legal determinations, permission decisions, access, disclosure, actual matching, record mutation, active configuration or live operations. Domain Identity owns economic descriptor meaning; authoritative owners retain decisions and actual behavior.

# Invariants

- Receipt description, actual disclosure and successful delivery are separate observations; no real payload or sharing.
- Typed references retain owner, edition and scope; absent or Unknown evidence is not a favorable or adverse finding.
- Design presence is not runtime implementation or execution evidence.

# Integration

```text
fictional owner-attributed scope-qualified reference metadata
    ↓
disclosure_receipt domain identity descriptive interface
    ↓
design evidence-review consumer
```

No real record content or effect-producing operation is defined.

# Scalability

No semantic limit is imposed on the number of scoped `disclosure_receipt` descriptions. Runtime and Database remain authoritative for actual capacity and resource isolation.

# Determinism

Equal synthetic metadata and owner-reported states retain meaning. Different kinds, editions or scopes cannot collapse by matching display labels; absent, Unknown and explicit reported states remain distinct.

# Resource safety

Only invented metadata labels and schema-kind descriptions are permitted. No real personal data or records, actual identifiers or evidence, secrets, network endpoints, live operations, actual privacy actions or authority processing.

# Errors

Missing owner attribution, mismatched scope or edition, absent result or unsupported descriptor kind remains unresolved. Owner-reported negative outcome remains attributed rather than reinterpreted as an identity decision or grant.

# Serialization

The illustrative typed reference/state fields in Ownership describe metadata only. Preserve owner, kind, scope and edition, differentiating absent and Unknown. No actual personal-data schema, evidence payload, credential format, wire or storage mechanism.

# Testing

Proposed synthetic case `ID142C-8024` — NotRun: Mock receipt R1 described, delivery NotRun; no disclosure assumed. The test qualifies only abstract metadata meaning; no real operation or implementation test is performed.

## Candidate 146: pending documentary reference clarification

This appendix proposes narrow reference-description extensions for owner adoption. Existing contracts and limits of authority remain authoritative; no implementation, active policy, authorization, actual data processing, or live operation is introduced. All examples are invented metadata. Preserve predecessor bytes and existing test statuses. Reference-field names are illustrative only; no wire schema or storage mechanism is defined.

**Legacy capability:** `rust/crates/domains/identity/src/federation/exchange/disclosure_binding.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4321`).

Add separately attributable purpose, recipient and selected claim-scope references, policy edition, observed protective decision reference and observed delivery reference to the receipt description, preserving the distinction between request, permitted scope and delivery. A partial receipt cannot establish a full exchange; a reported withdrawal does not retrospectively claim recall.

Fixture A146-R04: receipt for fictional scope X and Y reports only X delivered; Y has a later withdrawn decision. Expected: X remains reported delivered, Y not inferred delivered or currently permitted. **NotRun**; documentary oracle, not runtime evidence.

**Legacy capability:** `rust/crates/domains/identity/src/recovery/incomplete_disclosure.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4681`).

Retain original disclosure-operation reference, purpose, recipient and separately attributed partial/unknown delivery observations in the descriptive receipt; any separately observed current protective decision stays distinct from historical delivery. Do not infer completion, new disclosure, recall or operational replay.

Fixture A146-R10: receipt records partial delivery for original operation O10 and a later withdrawn protective result. Expected: original receipt remains partial; no new sharing or recall claimed; missing delivery scope remains Unknown. **NotRun**; documentary oracle, not runtime evidence.
