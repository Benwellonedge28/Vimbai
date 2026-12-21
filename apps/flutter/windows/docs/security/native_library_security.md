# Ownership

This file owns the proposed design-only contract for Windows native library artifact identity and source verification evidence. Exact location `apps/flutter/windows/docs/security/native_library_security.md`. [Owner master](../../WINDOWS-DESIGN.md) line 3105; SHA-256 `392640d17b831f4907810ca6cab5a2410703b06fc7510881d155474bf95ea06c`. Main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with previously reconciled 136 and 138–144 documentary overlays.



# Does not own

It does not own active system configuration, operational permission, executing commands or workloads, real credentials, live traffic, business effects or deployment. This is an owner-local engineering description and evidence interface, not an enacted runbook or a replacement for independent component/security/domain authority.

# Invariants

- Proposed diagnostic or review record: `WindowsLibraryRef{library_ref,abi_revision,artifact_digest_ref,verification_report_ref_or_absent}`.
- Specific synthetic case: same DLL name but artifact digest differs approved report; expected: mark library provenance incompatible.
- A record of an observation must retain scope, exact revision, source identity and explicit absence. Observed local or transport status is not a proof of a business/financial effect or authority determination.

# Integration

```text
reviewed owner contract and inert metadata inventory
    ↓
apps/flutter/windows/docs/security/native_library_security.md design evidence boundary
    ↓
independent reviewer or proposed verification fixture consumer
```

# Scalability

No semantic limit is imposed on the count of distinct Windows native library artifact identity and source verification evidence records, source owner references or reviewed evidence items. The declared scope and completeness must remain explicit across partially reviewed inventories; resource exhaustion cannot silently omit or upgrade evidence.

# Determinism

Same exact synthetic fields, interface/source revision and scope yield the stated classification, “mark library provenance incompatible”. Record order, labels or missing owner reports must not change the underlying identity. A new input revision requires separate evidence.

# Resource safety

Review bounded inert mock records or pinned source definitions only. Do not use credentials, connect services, access live data, write configuration, deploy, execute commands, or perform actual operations. Partial evidence review remains incomplete; future operational procedures require independent authorization and verified isolation.

# Errors

The specified discrepancy (same DLL name but artifact digest differs approved report) stays attributable to the reviewed record. Distinct absent, malformed, stale, ambiguous and conflicting evidence cannot be reclassified as success. No runtime error or security/financial decision is inferred from documentary labels.

# Serialization

Propose a versioned review envelope containing `WindowsLibraryRef{library_ref,abi_revision,artifact_digest_ref,verification_report_ref_or_absent}`, exact owner-qualified input revision, and expected versus observed classification. Preserve explicit absence, unknown, empty and immutable references. No actual secret values or executable configuration are part of this design.

# Testing

- `APPS145-APPS-FLUTTER-WINDOWS-DOCS-SECURITY-NATIVE-LIBRARY-SECURITY-MD` — **NotRun (proposed synthetic example)**: same DLL name but artifact digest differs approved report; expected: mark library provenance incompatible.
- Proposed mock-envelope round-trip preserves fields, source revision, attribution and unresolved states without performing actual operations.

No test run, implementation, deployment or operational qualification occurred. Actual usage remains held pending owner review, target-specific implementation and independently executed acceptance evidence.
