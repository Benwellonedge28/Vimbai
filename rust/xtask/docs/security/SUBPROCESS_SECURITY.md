# Ownership

This file owns the proposed design-only contract for XTASK subprocess descriptor declaration and evidence scope. Exact location `rust/xtask/docs/security/SUBPROCESS_SECURITY.md`. [Owner master](../../XTASK-DESIGN.md) line 3207; SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with previously reconciled 136 and 138–144 documentary overlays.



# Does not own

It does not own active system configuration, operational permission, executing commands or workloads, real credentials, live traffic, business effects or deployment. This is an owner-local engineering description and evidence interface, not an enacted runbook or a replacement for independent component/security/domain authority.

# Invariants

- Proposed diagnostic or review record: `SubprocessReview{target_descriptor_ref,argument_schema_ref,governance_report_ref_or_absent,reported_exit_state}`.
- Specific synthetic case: descriptor relationship missing reviewed argument schema; expected: mark subprocess qualification held; no subprocess launched.
- A record of an observation must retain scope, exact revision, source identity and explicit absence. Observed local or transport status is not a proof of a business/financial effect or authority determination.

# Integration

```text
reviewed owner contract and inert metadata inventory
    ↓
rust/xtask/docs/security/SUBPROCESS_SECURITY.md design evidence boundary
    ↓
independent reviewer or proposed verification fixture consumer
```

# Scalability

No semantic limit is imposed on the count of distinct XTASK subprocess descriptor declaration and evidence scope records, source owner references or reviewed evidence items. The declared scope and completeness must remain explicit across partially reviewed inventories; resource exhaustion cannot silently omit or upgrade evidence.

# Determinism

Same exact synthetic fields, interface/source revision and scope yield the stated classification, “mark subprocess qualification held; no subprocess launched”. Record order, labels or missing owner reports must not change the underlying identity. A new input revision requires separate evidence.

# Resource safety

Review bounded inert mock records or pinned source definitions only. Do not use credentials, connect services, access live data, write configuration, deploy, execute commands, or perform actual operations. Partial evidence review remains incomplete; future operational procedures require independent authorization and verified isolation.

# Errors

The specified discrepancy (descriptor relationship missing reviewed argument schema) stays attributable to the reviewed record. Distinct absent, malformed, stale, ambiguous and conflicting evidence cannot be reclassified as success. No runtime error or security/financial decision is inferred from documentary labels.

# Serialization

Propose a versioned review envelope containing `SubprocessReview{target_descriptor_ref,argument_schema_ref,governance_report_ref_or_absent,reported_exit_state}`, exact owner-qualified input revision, and expected versus observed classification. Preserve explicit absence, unknown, empty and immutable references. No actual secret values or executable configuration are part of this design.

# Testing

- `APPS145-RUST-XTASK-DOCS-SECURITY-SUBPROCESS-SECURITY-MD` — **NotRun (proposed synthetic example)**: descriptor relationship missing reviewed argument schema; expected: mark subprocess qualification held; no subprocess launched.
- Proposed mock-envelope round-trip preserves fields, source revision, attribution and unresolved states without performing actual operations.

No test run, implementation, deployment or operational qualification occurred. Actual usage remains held pending owner review, target-specific implementation and independently executed acceptance evidence.
