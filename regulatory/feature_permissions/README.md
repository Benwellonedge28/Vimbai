# Ownership

This file owns the proposed feature permissions navigation and scope index contract at `regulatory/feature_permissions/README.md`. Master inventory line 1278 names this exact path. Purpose: Define scope, owner and boundaries for feature permissions. Canonical owner or reference: regulatory/regulatory_capabilities/README.md. This design is a draft, not governing approval or an implemented file.

# Does not own

This file does not own legal interpretation or determination, policy approval, security/identity mechanisms, capability activation, jurisdiction identity, tax calculation, Workflow execution, financial accounting or ledger effects. Domain and authoritative references remain owned by their existing components. No external action, filing, communication, funds movement, permission or legal status follows from document existence.

# Invariants

This is a navigation/reference-only compatibility view of canonical `regulatory/regulatory_capabilities/README.md`, not a second requirement store, policy definition, or approval owner. The scope index lists the declared child dossiers, their current qualification state and canonical ownership references (accounting/README.md, banking_integrations/README.md, capability_references/README.md, cloud_services/README.md, financial_integrations/README.md, insurance/README.md, investment/README.md, invoicing/README.md, offline_services/README.md, payroll/README.md, taxation/README.md). It does not decide applicability or act as design authority. The separate family design owns record/lifecycle requirements. Resolve canonical scope/edition and only project supplied qualification; absent canonical reference remains unresolved.

Common boundary: stable scoped references retain distinct source edition, legal effective time and recording time, qualification state, review and supersession evidence. Missing, stale, conflicting and unreviewed remain explicit; only independently reviewed owner evidence may qualify a record, never directory or label presence.

# Integration

```text
independently sourced corporate requirement/evidence reference and proposed regulatory review record
   ↓
feature permissions navigation and scope index documentation boundary
   ↓
Capabilities (consume typed evidence; authority remains with existing owners)
```

The producer supplies references, not confidential source contents. The consumer receives evidence and explicit qualification status; no action, permission or financial effect is executed by this contract. Canonical input source: regulatory/regulatory_capabilities/README.md.

# Scalability

No semantic limit is imposed on eligible scoped feature permissions navigation and scope index records. Iterate stable IDs and revisions with configured page/work budgets. Partial coverage remains explicit; do not silently drop entries, reuse approval for another entity/activity, or treat a partial set as complete.

# Determinism

Snapshot exact source reference, entity, jurisdiction, activity, record revision, effective and recorded time and applicable review evidence before projection. Stable retrieval order uses scoped ID and revision; changed evidence yields a new unqualified edition until independently reviewed. Do not silently replace history.

# Resource safety

Use safe, bounded record processing, cancellation and scoped evidence references; preserve previously qualified history when incomplete. Classification: Internal; publish only approved nonconfidential content. Confidential evidence stays outside Git. No live regulated operations, real personal information, credentials, signing/crypto procedures, policy enforcement, external communications or payment execution.

# Errors

Distinguish unresolved source, scope mismatch, unsupported edition, missing review, stale/expired, conflict and truncated coverage. A missing authoritative reference, unknown status or exception never becomes authorization. Return stable reason/status metadata without private source contents or determinations.

# Serialization

Proposed versioned evidence envelope: stable record ID, source reference and edition, entity/jurisdiction/activity scope, effective interval, recording time, qualification status, review/approval reference, supersession reference. Subject-specific fields: capability reference, product activity, jurisdiction, externally reviewed status and source revision. Unknown and absent are distinct; preserve exact Money and currency when already supplied by the owner. No secret, personal payload, governing approval or runtime action material in this design.

# Testing

**Proposed isolated acceptance (NotRun):** A catalogue lists invoicing scope revision 2 and offline service expired scope. The second is pending independent review; display individual scope and status without a family-wide approved badge or inferred authority. If the canonical owner reference is missing, the compatibility view stays unresolved and makes no independent decision.

Master acceptance requirement: Versioned; source and approval references; reject unresolved references; no implicit authorization. Verify original source scope and qualification, preserved prior references, explicit mismatch or pending result, and absence of unintended state change. No official legal evidence, runtime implementation, hosted CI, governing owner approval or feature acceptance is claimed; static document checks only.
