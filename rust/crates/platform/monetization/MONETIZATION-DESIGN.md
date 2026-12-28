**Status:** design specification. It is not evidence that anything described here is implemented.

### Vimbai Monetization Crate — Comprehensive System Design

Architecture: Universal, modular, extensible, offline-first commercial infrastructure Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai) Design status: Proposed architecture; implementation and repository reconciliation required Language: Safe Rust, following the existing Rust 2021 workspace

### 1\. Repository inspection

I accessed the actual Vimbai repository through the Repository Manager and inspected its Rust workspace manifest and crate directory inventory.

The inspected commit is:

`f4e086f27f76e40a8ff77a2176b82a42422f342a`

The repository contains 2,280 tree entries, including 694 entries under `rust/crates/`.

The existing workspace already separates responsibilities into several architectural layers:

| Existing location         | Responsibility                        |
| ------------------------- | ------------------------------------- |
| rust/crates/common/       | Shared foundations                    |
| rust/crates/kernel/       | Ledger infrastructure                 |
| rust/crates/domains/      | Business and financial domains        |
| rust/crates/platform/     | Shared platform services              |
| rust/crates/application/  | Application orchestration             |
| rust/crates/adapters/     | External and infrastructure adapters  |
| rust/crates/calculations/ | Financial calculations                |
| rust/apps/                | Executable applications               |
| rust/xtask/               | Repository engineering and validation |

Relevant existing crates include:

* `domains/payments`

* `domains/security`

* `domains/identity`

* `domains/invoicing`

* `domains/audit`

* `platform/identity`

* `platform/tenancy`

* `platform/access-control/rbac`

* `platform/access-control/abac`

* `platform/offline-sync`

* `platform/events`

* `platform/notifications`

* `platform/webhooks`

* `kernel/ledger-core`

* `kernel/ledger-services`

No standalone monetization crate appears in the inspected workspace manifest or crate inventory.

The proposed location is therefore:

```text
rust/crates/platform/monetization/
```

This placement treats monetization as shared platform infrastructure rather than an accounting calculation or a feature belonging exclusively to one Book.

The directory inventory alone does not establish whether individual existing modules already implement some monetization responsibilities. Those implementations must be reconciled before introducing new authorities.

### 2\. Fundamental architectural mandate

Adding a new Book must never require rewriting the monetization engine, modifying existing Book monetization policies or duplicating subscription infrastructure.

Monetization shall be divided into:

* A universal commercial engine.

* Versioned commercial contracts.

* Independently extensible Book monetization profiles.

* Shared infrastructure adapters.

* Book-specific capability and policy mappings.

The universal engine must not depend directly on Personal, Household, Community, Company or any other concrete Book type.

Universal Monetization Engine

Billing · Entitlements · Trials · Pricing · Resources · Subscriptions

Book Monetization Contract

Versioned profile registration and capability resolution

Personal

Independent profile

Household

Independent profile

Community

Independent profile

Sole Trader

Independent profile

Partnership

Independent profile

Company

Independent profile

Nonprofit

Independent profile

Cooperative

Independent profile

Future Book types

Add a profile without rewriting the engine

### 3\. Architectural principles

The monetization crate shall follow these mandatory principles.

| ID      | Principle             | Requirement                                                               |
| ------- | --------------------- | ------------------------------------------------------------------------- |
| MON-001 | Extensibility         | New Book types require only their own commercial profiles and integration |
| MON-002 | Single authority      | One authoritative commercial decision chain                               |
| MON-003 | Book isolation        | Subscriptions and entitlements remain independently scoped                |
| MON-004 | Offline-first         | Supported capabilities operate without continuous internet connectivity   |
| MON-005 | Security equality     | Security protections are not premium features                             |
| MON-006 | Data ownership        | Users retain ownership of their financial records                         |
| MON-007 | No custody            | Monetization does not become a customer money-transfer service            |
| MON-008 | Dynamic configuration | Prices, plans and allowances are externally configurable                  |
| MON-009 | Resilience            | Commercial infrastructure failure must not corrupt financial records      |
| MON-010 | Concurrency           | Concurrent subscription operations remain consistent                      |
| MON-011 | Global operation      | Multiple currencies, jurisdictions, languages and payment channels        |
| MON-012 | Portability           | Cancellation does not prevent legitimate financial data export            |
| MON-013 | Privacy               | No selling financial data or advertising-based monetization               |
| MON-014 | Safe Rust             | No newly introduced unsafe Rust                                           |
| MON-015 | Scalability           | No arbitrary hard-coded commercial capacity limits                        |
| MON-016 | Compatibility         | Existing subscriptions survive catalogue and profile evolution            |
| MON-017 | Transparency          | No hidden charges or silent paid conversions                              |
| MON-018 | Sovereignty           | Support independent and self-hosted deployments                           |
| MON-019 | Verifiability         | Commercial decisions produce independently auditable evidence             |
| MON-020 | Separation            | Commercial entitlements never replace RBAC or ABAC                        |

### 4\. First-launch commercial profiles

The architecture shall accommodate the following proposed launch Books.

| Book        | Permanent free plan | Starting price | Entry-tier trial |
| ----------- | ------------------- | -------------- | ---------------- |
| Personal    | Yes                 | $3             | No               |
| Household   | Proposed no         | $5             | 7 days           |
| Community   | Proposed no         | $5             | 7 days           |
| Sole Trader | Pending             | Pending        | 7 days           |
| Partnership | Pending             | Pending        | 7 days           |
| Company     | Pending             | Pending        | 7 days           |
| Nonprofit   | Pending             | Pending        | 7 days           |
| Cooperative | Pending             | Pending        | 7 days           |

Future Book types may include Trust, Estate, Government, Public Institution, Financial Institution, Insurance, Investment Fund and International Organisation.

None of these future Book types shall require a separate billing engine.

### 5\. Comprehensive directory structure

The following is the proposed target structure, not a claim that these files already exist.

### 5.1 Crate root

```text
rust/crates/platform/monetization/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── CHANGELOG.md
├── src/
├── configuration/
├── contracts/
├── migrations/
├── tests/
├── benches/
├── fuzz/
├── examples/
└── docs/
```

### 5.2 Source root

```text
src/
├── lib.rs
├── error.rs
├── prelude.rs
├── foundation/
├── registry/
├── catalogue/
├── profiles/
├── capabilities/
├── pricing/
├── policy/
├── subscriptions/
├── trials/
├── entitlements/
├── billing/
├── payments/
├── resources/
├── metering/
├── promotions/
├── referrals/
├── sponsorship/
├── licensing/
├── distribution/
├── conversion/
├── portability/
├── security/
├── concurrency/
├── resilience/
├── persistence/
├── events/
├── notifications/
├── compliance/
├── audit/
├── observability/
├── commercial_metrics/
├── administration/
├── interfaces/
└── integration/
```

Every Rust module directory shall have an appropriate `mod.rs` or repository-compatible module entry point.

### 6\. Foundation subsystem

The foundation provides shared commercial types without duplicating authoritative types already provided by Vimbai's common crate.

```text
src/foundation/
├── mod.rs
├── identifiers/
│   ├── mod.rs
│   ├── book_type.rs
│   ├── profile.rs
│   ├── plan.rs
│   ├── subscription.rs
│   ├── entitlement.rs
│   ├── invoice.rs
│   ├── payment.rs
│   ├── resource.rs
│   └── capability.rs
├── monetary/
│   ├── mod.rs
│   ├── amount.rs
│   ├── currency.rs
│   ├── precision.rs
│   ├── rounding.rs
│   └── allocation.rs
├── temporal/
│   ├── mod.rs
│   ├── clock.rs
│   ├── duration.rs
│   ├── billing_period.rs
│   ├── effective_period.rs
│   └── expiration.rs
├── versioning/
│   ├── mod.rs
│   ├── schema_version.rs
│   ├── contract_version.rs
│   ├── policy_version.rs
│   └── compatibility.rs
├── context/
│   ├── mod.rs
│   ├── commercial_context.rs
│   ├── deployment_context.rs
│   ├── jurisdiction_context.rs
│   └── request_context.rs
├── invariants.rs
├── validation.rs
├── idempotency.rs
└── diagnostics.rs
```

### Foundation requirements

Monetary calculations must use exact decimal arithmetic, compatible with the existing workspace's `bigdecimal` dependency. Binary floating-point arithmetic must not determine invoice totals, taxes, refunds or customer balances.

Identifiers must remain stable across migrations, deployments and catalogue changes.

Book type identifiers must be extensible rather than represented exclusively by a closed enumeration that requires modification whenever a Book is introduced.

### 7\. Book monetization registry

The registry is the most important subsystem for achieving your requirement that new Books must not cause a rewrite.

```text
src/registry/
├── mod.rs
├── contracts/
│   ├── mod.rs
│   ├── book_profile.rs
│   ├── profile_provider.rs
│   ├── capability_provider.rs
│   ├── policy_provider.rs
│   ├── resource_provider.rs
│   └── compatibility_contract.rs
├── discovery/
│   ├── mod.rs
│   ├── manifest.rs
│   ├── manifest_loader.rs
│   ├── package_discovery.rs
│   ├── signature_verification.rs
│   └── dependency_discovery.rs
├── registration/
│   ├── mod.rs
│   ├── registrar.rs
│   ├── registration_request.rs
│   ├── registration_result.rs
│   ├── duplicate_detection.rs
│   └── namespace_validation.rs
├── resolution/
│   ├── mod.rs
│   ├── profile_resolver.rs
│   ├── version_resolver.rs
│   ├── capability_resolver.rs
│   └── dependency_resolver.rs
├── lifecycle/
│   ├── mod.rs
│   ├── activation.rs
│   ├── deactivation.rs
│   ├── retirement.rs
│   ├── replacement.rs
│   ├── rollback.rs
│   └── migration.rs
├── repository.rs
├── registry.rs
├── validation.rs
└── diagnostics.rs
```

### 7.1 Universal profile contract

Illustrative Rust contract:

```rust
pub trait BookMonetizationProfile: Send + Sync {
    fn descriptor(&self) -> &ProfileDescriptor;

    fn catalogue(&self) -> &PlanCatalogue;

    fn trial_policy(
        &self,
        plan: &PlanId,
    ) -> Result<TrialPolicy, MonetizationError>;

    fn capability_policy(
        &self,
        plan: &PlanId,
    ) -> Result<CapabilityPolicy, MonetizationError>;

    fn resource_policy(
        &self,
        plan: &PlanId,
    ) -> Result<ResourcePolicy, MonetizationError>;

    fn expiration_policy(
        &self,
        plan: &PlanId,
    ) -> Result<ExpirationPolicy, MonetizationError>;
}
```

The exact types must be reconciled with existing repository contracts before implementation.

### 7.2 Registration rules

A Book profile must declare its stable identifier, supported contract versions, subscription catalogue, capability namespace, trial policies, resource policies, expiration behaviour and compatibility requirements.

The registry must reject invalid, unsigned, conflicting or incompatible production profiles.

Ordinary commercial profiles should be declarative configuration packages. Arbitrary downloaded native Rust libraries must not be loaded into production processes.

Specialised executable adapters, where genuinely necessary, should be compiled through trusted composition or executed through an appropriately isolated extension boundary.

### 8\. Independent Book profiles

```text
src/profiles/
├── mod.rs
├── shared/
│   ├── mod.rs
│   ├── descriptor.rs
│   ├── declarative_profile.rs
│   ├── profile_builder.rs
│   ├── profile_validator.rs
│   ├── capability_mapping.rs
│   └── policy_mapping.rs
├── personal/
├── household/
├── community/
├── sole_trader/
├── partnership/
├── company/
├── nonprofit/
└── cooperative/
```

Each Book profile follows a common structural contract.

```text
<book_type>/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── mapping.rs
│   ├── dependencies.rs
│   └── restrictions.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   ├── computation.rs
│   └── intelligence.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

This template applies independently to every launch Book. Purely declarative profiles should not be forced to contain unnecessary executable source files.

### 9\. Personal monetization profile

```text
src/profiles/personal/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── basic.rs
│   ├── essential.rs
│   ├── premium.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── accounting.rs
│   ├── budgeting.rs
│   ├── analysis.rs
│   ├── forecasting.rs
│   ├── automation.rs
│   ├── intelligence.rs
│   ├── wealth.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── local_storage.rs
│   ├── managed_storage.rs
│   ├── synchronisation.rs
│   ├── computation.rs
│   └── intelligence.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

### 9.1 Personal subscription catalogue

| Plan          | Monthly price | Trial          |
| ------------- | ------------- | -------------- |
| Basic         | Free          | Not applicable |
| Essential     | $3            | None           |
| Standard      | $5            | 7 days         |
| Professional  | $20           | 7 days         |
| Advanced      | $50           | 7 days         |
| Executive     | $100          | 7 days         |
| Private       | $200          | 7 days         |
| Private Plus  | $500          | 7 days         |
| Private Elite | $1,000        | 7 days         |
| Bespoke       | $1,000+       | 7 days         |

### 9.2 Permanent Basic guarantees

Basic shall provide core local financial recording, transaction history, accounting balances, fundamental statements, local backup, restoration, data export and security.

Basic shall not provide:

* Budgeting.

* Financial analysis.

* Forecasting.

* Financial recommendations.

* Premium automation.

* AI financial intelligence.

* Vimbai-managed storage.

* Cloud backup.

* Cloud synchronisation.

* Cloud computation.

Basic must not require periodic commercial server validation to continue supported local accounting operations.

The $3 Essential plan shall never issue trial entitlements. Higher Personal plans shall support optional seven-day trials.

### 10\. Household monetization profile

```text
src/profiles/household/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── membership.rs
│   ├── payer.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── shared_finances.rs
│   ├── household_budgeting.rs
│   ├── allowances.rs
│   ├── savings_goals.rs
│   ├── debt_planning.rs
│   ├── household_assets.rs
│   ├── family_wealth.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   ├── computation.rs
│   └── intelligence.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── member_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

Proposed pricing:

`$5 → $10 → $20 → $50 → $100 → $200 → $500 → $1,000 → Bespoke`

Household subscriptions shall be independently scoped to the Household Book. Household members shall not automatically receive premium Personal entitlements.

The subscription payer may change without changing ownership of the underlying financial records.

### 11\. Community monetization profile

```text
src/profiles/community/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── membership.rs
│   ├── global_membership.rs
│   ├── branch_policy.rs
│   ├── payer.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── membership.rs
│   ├── contributions.rs
│   ├── donations.rs
│   ├── fundraising.rs
│   ├── welfare.rs
│   ├── projects.rs
│   ├── restricted_funds.rs
│   ├── savings_groups.rs
│   ├── governance.rs
│   ├── branches.rs
│   ├── consolidation.rs
│   ├── international_operations.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   ├── computation.rs
│   ├── intelligence.rs
│   └── distributed_resources.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── member_binding.rs
│   ├── identity_requirement.rs
│   ├── branch_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

### 11.1 Proposed Community prices

| Plan               | Monthly price |
| ------------------ | ------------- |
| Essential          | $5            |
| Standard           | $10           |
| Professional       | $20           |
| Advanced           | $50           |
| Executive          | $100          |
| Community Plus     | $200          |
| Community Premium  | $500          |
| Community Elite    | $1,000        |
| Institutional      | $2,000        |
| Institutional Plus | $5,000        |
| Bespoke            | $5,000+       |

### 11.2 Mandatory global membership contract

Every active Community member must have an independent Vimbai identity.

The monetization profile shall consume membership and identity evidence from their authoritative services rather than maintain a competing membership database.

Community requirements include worldwide membership, multiple currencies, international branches, geographically distributed governance, independent member identities and permission-controlled participation.

Membership shall not require a paid Personal subscription.

The Community subscription shall not automatically grant access to members' Personal financial records.

No additional charge shall arise merely because a member lives in another country. Managed infrastructure consumption may affect commercial allowances.

### 12\. Sole Trader monetization profile

```text
src/profiles/sole_trader/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── business_accounting.rs
│   ├── owner_capital.rs
│   ├── drawings.rs
│   ├── inventory.rs
│   ├── invoicing.rs
│   ├── taxation.rs
│   ├── cash_flow.rs
│   ├── costing.rs
│   ├── payroll.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   └── computation.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

The profile must support informal and formally registered sole traders, freelancers, independent professionals and small-scale businesses.

Commercial prices and feature allocations remain pending approval.

### 13\. Partnership monetization profile

```text
src/profiles/partnership/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── partner_authority.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── partner_capital.rs
│   ├── current_accounts.rs
│   ├── profit_distribution.rs
│   ├── partnership_agreements.rs
│   ├── admission.rs
│   ├── retirement.rs
│   ├── dissolution.rs
│   ├── business_operations.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   └── computation.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── partner_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

Partnership monetization must remain separate from the actual partnership accounting calculations and ownership records.

### 14\. Company monetization profile

```text
src/profiles/company/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── corporate_authority.rs
│   ├── group_policy.rs
│   ├── procurement_policy.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── corporate_accounting.rs
│   ├── share_capital.rs
│   ├── shareholders.rs
│   ├── dividends.rs
│   ├── payroll.rs
│   ├── inventory.rs
│   ├── procurement.rs
│   ├── manufacturing.rs
│   ├── costing.rs
│   ├── taxation.rs
│   ├── treasury.rs
│   ├── financial_reporting.rs
│   ├── consolidation.rs
│   ├── subsidiaries.rs
│   ├── enterprise_integrations.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   ├── computation.rs
│   ├── intelligence.rs
│   └── dedicated_infrastructure.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── organisation_binding.rs
│   ├── group_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

The same Company profile should accommodate a single-person company, multinational corporation or international corporate group.

Industry-specific capabilities should be expressed through capability bundles and industry profiles rather than duplicating the Company monetization engine.

### 15\. Nonprofit monetization profile

```text
src/profiles/nonprofit/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── eligibility.rs
│   ├── sponsorship.rs
│   ├── grant_policy.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── fund_accounting.rs
│   ├── grants.rs
│   ├── donations.rs
│   ├── donor_reporting.rs
│   ├── restricted_funds.rs
│   ├── programme_accounting.rs
│   ├── humanitarian_operations.rs
│   ├── international_reporting.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   └── computation.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── organisation_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

Discounted nonprofit subscriptions and sponsored subscriptions may be supported without embedding permanent discounts into the universal engine.

### 16\. Cooperative monetization profile

```text
src/profiles/cooperative/
├── mod.rs
├── profile.rs
├── descriptor.rs
├── registration.rs
├── catalogue/
│   ├── mod.rs
│   ├── plans.rs
│   ├── features.rs
│   └── compatibility.rs
├── policies/
│   ├── mod.rs
│   ├── trial.rs
│   ├── subscription.rs
│   ├── membership.rs
│   ├── governance.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── expiration.rs
│   ├── offline.rs
│   └── cancellation.rs
├── capabilities/
│   ├── mod.rs
│   ├── member_capital.rs
│   ├── member_contributions.rs
│   ├── cooperative_shares.rs
│   ├── surplus_distribution.rs
│   ├── patronage.rs
│   ├── collective_procurement.rs
│   ├── production.rs
│   ├── inventory.rs
│   ├── democratic_governance.rs
│   └── mapping.rs
├── resources/
│   ├── mod.rs
│   ├── storage.rs
│   ├── synchronisation.rs
│   └── computation.rs
├── integration/
│   ├── mod.rs
│   ├── book_binding.rs
│   ├── member_binding.rs
│   ├── entitlement_mapping.rs
│   └── lifecycle_mapping.rs
└── validation.rs
```

### 17\. Universal catalogue subsystem

```text
src/catalogue/
├── mod.rs
├── catalogue.rs
├── repository.rs
├── plans/
│   ├── mod.rs
│   ├── definition.rs
│   ├── identifier.rs
│   ├── classification.rs
│   ├── inheritance.rs
│   ├── dependencies.rs
│   ├── exclusions.rs
│   ├── compatibility.rs
│   └── validation.rs
├── publication/
│   ├── mod.rs
│   ├── draft.rs
│   ├── approval.rs
│   ├── publisher.rs
│   ├── signature.rs
│   ├── activation.rs
│   ├── effective_dates.rs
│   ├── rollback.rs
│   └── retirement.rs
├── discovery/
│   ├── mod.rs
│   ├── book_scope.rs
│   ├── availability.rs
│   ├── comparison.rs
│   ├── filtering.rs
│   └── localisation.rs
├── migration.rs
└── validation.rs
```

The catalogue must support arbitrary numbers of plans, regional variations, bespoke contracts, annual or other billing periods, grandfathered subscriptions and versioned feature allocations.

Plan names and prices must not be compiled into the universal engine.

### 18\. Capability subsystem

```text
src/capabilities/
├── mod.rs
├── definition.rs
├── identifier.rs
├── namespace.rs
├── registry.rs
├── classification.rs
├── dependencies.rs
├── exclusions.rs
├── bundles/
│   ├── mod.rs
│   ├── bundle.rs
│   ├── composition.rs
│   └── validation.rs
├── resolution/
│   ├── mod.rs
│   ├── resolver.rs
│   ├── inheritance.rs
│   ├── dependency_graph.rs
│   └── effective_capabilities.rs
├── enforcement/
│   ├── mod.rs
│   ├── capability_request.rs
│   ├── capability_decision.rs
│   ├── operation_binding.rs
│   └── enforcement_contract.rs
└── diagnostics.rs
```

Capabilities should use stable namespaced identifiers.

Illustrative examples:

```text
accounting.record.transaction
accounting.statement.balance_sheet
budgeting.create
analytics.cash_flow
storage.managed.write
sync.managed.execute

personal.wealth.analysis
household.allowance.manage
community.contribution.manage
community.branch.consolidate
company.group.consolidate
nonprofit.grant.report
cooperative.surplus.distribute
```

The universal engine must resolve these identifiers without understanding the internal financial implementation of each capability.

### 19\. Pricing subsystem

```text
src/pricing/
├── mod.rs
├── price.rs
├── price_book.rs
├── pricing_engine.rs
├── billing_interval.rs
├── quotation/
│   ├── mod.rs
│   ├── request.rs
│   ├── quote.rs
│   ├── quote_line.rs
│   ├── expiration.rs
│   └── verification.rs
├── regional/
│   ├── mod.rs
│   ├── region.rs
│   ├── regional_price.rs
│   ├── jurisdiction.rs
│   └── availability.rs
├── currency/
│   ├── mod.rs
│   ├── conversion.rs
│   ├── exchange_rate.rs
│   ├── rate_evidence.rs
│   └── rounding.rs
├── adjustments/
│   ├── mod.rs
│   ├── discount.rs
│   ├── surcharge.rs
│   ├── credit.rs
│   └── proration.rs
├── grandfathering/
│   ├── mod.rs
│   ├── agreement.rs
│   ├── eligibility.rs
│   └── migration.rs
└── validation.rs
```

Pricing must support local currencies, regional affordability, applicable taxes, enterprise quotations and negotiated agreements.

A price change must not silently modify an existing contractual subscription.

### 20\. Commercial policy engine

```text
src/policy/
├── mod.rs
├── engine.rs
├── context.rs
├── decision.rs
├── evaluator.rs
├── precedence.rs
├── repository.rs
├── rules/
│   ├── mod.rs
│   ├── eligibility.rs
│   ├── subscription.rs
│   ├── trial.rs
│   ├── entitlement.rs
│   ├── resource.rs
│   ├── regional.rs
│   └── deployment.rs
├── protection/
│   ├── mod.rs
│   ├── security_equality.rs
│   ├── data_ownership.rs
│   ├── accounting_integrity.rs
│   ├── book_isolation.rs
│   ├── no_hidden_charges.rs
│   └── consumer_protection.rs
└── diagnostics.rs
```

A commercial policy decision must be deterministic for the same authoritative inputs, policy version and effective time.

Book profiles may introduce restrictions and commercial variations but must never override fundamental security, data ownership or ledger integrity protections.

### 21\. Subscription subsystem

```text
src/subscriptions/
├── mod.rs
├── subscription.rs
├── repository.rs
├── commands.rs
├── queries.rs
├── state/
│   ├── mod.rs
│   ├── lifecycle.rs
│   ├── billing_status.rs
│   ├── entitlement_status.rs
│   └── transition.rs
├── lifecycle/
│   ├── mod.rs
│   ├── creation.rs
│   ├── activation.rs
│   ├── renewal.rs
│   ├── cancellation.rs
│   ├── expiration.rs
│   ├── suspension.rs
│   ├── reactivation.rs
│   └── termination.rs
├── changes/
│   ├── mod.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── plan_change.rs
│   ├── proration.rs
│   ├── scheduling.rs
│   └── rollback.rs
├── agreements/
│   ├── mod.rs
│   ├── contract.rs
│   ├── consent.rs
│   ├── renewal_consent.rs
│   ├── price_change.rs
│   └── terms_version.rs
├── payer/
│   ├── mod.rs
│   ├── payer_binding.rs
│   ├── payer_change.rs
│   ├── delegated_payment.rs
│   └── authority.rs
└── scheduler.rs
```

### Subscription lifecycle

Book created

Free planIf eligible

TrialIf eligible

PaymentImmediate purchase

Active paid subscription

Renew

Change plan

Expire

Expiration behaviour is resolved through the individual Book profile.

Subscription transitions must be atomic, idempotent and auditable.

Billing status, subscription lifecycle and entitlement status should be represented separately to avoid an excessively complex combined state machine.

### 22\. Universal trial subsystem

```text
src/trials/
├── mod.rs
├── trial.rs
├── policy.rs
├── repository.rs
├── eligibility/
│   ├── mod.rs
│   ├── plan_eligibility.rs
│   ├── book_eligibility.rs
│   ├── previous_trials.rs
│   └── abuse_prevention.rs
├── lifecycle/
│   ├── mod.rs
│   ├── offer.rs
│   ├── activation.rs
│   ├── skip.rs
│   ├── conversion.rs
│   ├── expiration.rs
│   └── fallback.rs
├── resources/
│   ├── mod.rs
│   ├── allowance.rs
│   ├── reservation.rs
│   └── enforcement.rs
├── timing/
│   ├── mod.rs
│   ├── trusted_clock.rs
│   ├── duration.rs
│   └── expiration_scheduler.rs
└── events.rs
```

### Trial rules

| Rule                 | Requirement                     |
| -------------------- | ------------------------------- |
| Standard duration    | Seven days                      |
| Trial activation     | Explicit user choice            |
| Trial skipping       | Supported                       |
| Personal $3 trial    | Prohibited                      |
| Personal $5+ trials  | Supported                       |
| Automatic charging   | Requires valid explicit consent |
| Trial resource usage | Configurable allowances         |
| Trial expiration     | Profile-specific fallback       |
| Repeat trials        | Governed by eligibility policy  |

A seven-day trial should represent 168 elapsed hours from authoritative activation, rather than depend on a user's local calendar or time zone.

Trial eligibility must be configurable per plan, not globally hard-coded per Book.

### 23\. Entitlement subsystem

```text
src/entitlements/
├── mod.rs
├── entitlement.rs
├── authority.rs
├── repository.rs
├── grants/
│   ├── mod.rs
│   ├── grant.rs
│   ├── issuer.rs
│   ├── scope.rs
│   ├── revocation.rs
│   └── expiration.rs
├── evaluation/
│   ├── mod.rs
│   ├── evaluator.rs
│   ├── resolver.rs
│   ├── decision.rs
│   ├── inheritance.rs
│   └── restrictions.rs
├── tokens/
│   ├── mod.rs
│   ├── claims.rs
│   ├── encoding.rs
│   ├── signing.rs
│   ├── verification.rs
│   ├── key_rotation.rs
│   └── replay_protection.rs
├── offline/
│   ├── mod.rs
│   ├── permanent_access.rs
│   ├── premium_lease.rs
│   ├── local_cache.rs
│   ├── trusted_clock.rs
│   ├── clock_rollback.rs
│   ├── grace_period.rs
│   ├── refresh.rs
│   ├── reconciliation.rs
│   └── recovery.rs
└── diagnostics.rs
```

### 23.1 Authorisation chain

An operation is permitted only when all applicable authorities approve it.

Identity authenticated

Book relationship verified

RBAC and ABAC authorised

Commercial entitlement valid

Resource admission approved

Domain invariants satisfied

Operation permitted

A paid subscription must never bypass accounting rules, grant unauthorised access or elevate a user's organisational permissions.

### 24\. Billing subsystem

```text
src/billing/
├── mod.rs
├── billing_account.rs
├── engine.rs
├── repository.rs
├── cycles/
│   ├── mod.rs
│   ├── cycle.rs
│   ├── schedule.rs
│   ├── renewal.rs
│   └── closing.rs
├── invoices/
│   ├── mod.rs
│   ├── invoice.rs
│   ├── line_item.rs
│   ├── numbering.rs
│   ├── generation.rs
│   ├── issuance.rs
│   ├── correction.rs
│   ├── credit_note.rs
│   └── receipt.rs
├── taxes/
│   ├── mod.rs
│   ├── jurisdiction.rs
│   ├── tax_policy.rs
│   ├── calculation.rs
│   ├── exemption.rs
│   └── evidence.rs
├── adjustments/
│   ├── mod.rs
│   ├── discount.rs
│   ├── credit.rs
│   ├── refund.rs
│   ├── proration.rs
│   └── correction.rs
├── collection/
│   ├── mod.rs
│   ├── collection_request.rs
│   ├── renewal_collection.rs
│   ├── payment_failure.rs
│   ├── retry_policy.rs
│   ├── grace_period.rs
│   └── reconciliation.rs
└── reporting.rs
```

Commercial billing records must remain separate from the financial records maintained inside customer Books.

Where existing invoicing or ledger services already provide authoritative functions, this subsystem must delegate to those services.

### 25\. Payment subsystem

```text
src/payments/
├── mod.rs
├── contracts/
│   ├── mod.rs
│   ├── payment_provider.rs
│   ├── provider_capabilities.rs
│   ├── payment_request.rs
│   └── payment_result.rs
├── providers/
│   ├── mod.rs
│   ├── registry.rs
│   ├── selection.rs
│   └── availability.rs
├── checkout/
│   ├── mod.rs
│   ├── payment_intent.rs
│   ├── session.rs
│   ├── confirmation.rs
│   └── expiration.rs
├── verification/
│   ├── mod.rs
│   ├── payment_status.rs
│   ├── verification.rs
│   └── reconciliation.rs
├── webhooks/
│   ├── mod.rs
│   ├── signature.rs
│   ├── deduplication.rs
│   ├── ordering.rs
│   ├── processing.rs
│   └── dead_letter.rs
├── disputes/
│   ├── mod.rs
│   ├── refund.rs
│   ├── chargeback.rs
│   └── evidence.rs
└── adapters/
    ├── mod.rs
    ├── shared_payment_service.rs
    ├── web_checkout.rs
    ├── mobile_store.rs
    ├── telecom_billing.rs
    ├── voucher.rs
    └── sandbox.rs
```

Vimbai shall collect payment for its own software subscriptions through appropriate payment channels without becoming a general-purpose custodian of customer funds.

Provider credentials, card details and webhook cryptography must be handled through existing security and payment boundaries.

Mobile distribution must respect applicable platform billing requirements.

### 26\. Resource management subsystem

```text
src/resources/
├── mod.rs
├── resource.rs
├── registry.rs
├── allowance.rs
├── admission.rs
├── reservation.rs
├── consumption.rs
├── release.rs
├── enforcement.rs
├── storage/
│   ├── mod.rs
│   ├── local_policy.rs
│   ├── managed_policy.rs
│   ├── allocation.rs
│   ├── usage.rs
│   ├── retention.rs
│   └── deprovisioning.rs
├── synchronisation/
│   ├── mod.rs
│   ├── admission.rs
│   ├── device_policy.rs
│   ├── transfer_usage.rs
│   └── revocation.rs
├── computation/
│   ├── mod.rs
│   ├── compute_policy.rs
│   ├── job_admission.rs
│   ├── compute_usage.rs
│   └── cancellation.rs
├── intelligence/
│   ├── mod.rs
│   ├── inference_policy.rs
│   ├── inference_usage.rs
│   ├── provider_cost.rs
│   └── budget_enforcement.rs
└── dedicated/
    ├── mod.rs
    ├── allocation.rs
    ├── capacity.rs
    ├── isolation.rs
    └── release.rs
```

Commercial allowances must be dynamic, versioned and configurable.

There must be a distinction between an arbitrary software limit and a legitimate resource allowance purchased through a subscription.

For example, a Community Book should not have a hard-coded maximum number of members, but its managed infrastructure consumption may require additional purchased capacity.

### 27\. Metering subsystem

```text
src/metering/
├── mod.rs
├── meter.rs
├── registry.rs
├── measurement.rs
├── usage_event.rs
├── aggregation.rs
├── deduplication.rs
├── reservation.rs
├── settlement.rs
├── rating.rs
├── reconciliation.rs
├── cost_attribution.rs
├── usage_statement.rs
├── repository.rs
└── privacy.rs
```

Metering may measure managed storage, network transfer, computation, AI inference and dedicated infrastructure consumption.

It must not collect unnecessary financial transaction descriptions or private financial content.

Usage-based charging shall require an applicable commercial agreement. Metering alone must not authorise a charge.

### 28\. Promotions, referrals and sponsorship

```text
src/promotions/
├── mod.rs
├── campaign.rs
├── promotion.rs
├── coupon.rs
├── eligibility.rs
├── redemption.rs
├── expiration.rs
├── stacking.rs
├── abuse_prevention.rs
└── repository.rs

src/referrals/
├── mod.rs
├── referral_code.rs
├── referral_link.rs
├── attribution.rs
├── eligibility.rs
├── reward.rs
├── vesting.rs
├── reversal.rs
├── fraud_detection.rs
└── repository.rs

src/sponsorship/
├── mod.rs
├── sponsor.rs
├── beneficiary.rs
├── agreement.rs
├── activation.rs
├── renewal.rs
├── termination.rs
├── gifts/
│   ├── mod.rs
│   ├── gift_subscription.rs
│   ├── redemption.rs
│   ├── expiration.rs
│   └── verification.rs
└── repository.rs
```

This allows an individual, business, donor or institution to sponsor another Book's subscription without receiving access to its financial records.

Referral rewards may include commercial credits, discounts or feature access under approved policies.

### 29\. Licensing and self-hosting

```text
src/licensing/
├── mod.rs
├── licence.rs
├── licence_authority.rs
├── licence_claims.rs
├── issuance.rs
├── verification.rs
├── renewal.rs
├── revocation.rs
├── deployments/
│   ├── mod.rs
│   ├── managed_cloud.rs
│   ├── self_hosted.rs
│   ├── sovereign.rs
│   ├── disconnected.rs
│   └── hybrid.rs
├── offline/
│   ├── mod.rs
│   ├── licence_package.rs
│   ├── activation.rs
│   ├── verification.rs
│   └── renewal_package.rs
└── repository.rs
```

Self-hosted deployments must not depend on Vimbai's managed cloud for every financial operation.

Proposed commercial models include subscriptions, enterprise licences, offline licence packages and separately purchased managed services.

No licensing mechanism can guarantee perfect revocation on indefinitely disconnected, user-controlled hardware. The design must explicitly account for this limitation.

### 30\. Distribution and resale

```text
src/distribution/
├── mod.rs
├── channel.rs
├── channel_registry.rs
├── agreements.rs
├── attribution.rs
├── partners/
│   ├── mod.rs
│   ├── reseller.rs
│   ├── telecommunications.rs
│   ├── institutional.rs
│   └── distributor.rs
├── settlement/
│   ├── mod.rs
│   ├── commission.rs
│   ├── reconciliation.rs
│   └── statement.rs
└── compliance.rs
```

This subsystem enables future telecommunications partnerships, enterprise distribution, reseller agreements and institution-sponsored subscriptions.

Distribution partners must not acquire access to private financial data through commercial attribution.

### 31\. Conversion and subscription discovery

```text
src/conversion/
├── mod.rs
├── book_context.rs
├── feature_discovery.rs
├── plan_comparison.rs
├── recommendation.rs
├── trial_offer.rs
├── upgrade_context.rs
├── checkout_entry.rs
├── consent.rs
├── dismissal.rs
├── accessibility.rs
└── localisation.rs
```

### Mandatory user experience

Subscription plans shall be displayed only within the relevant Book context.

### My Books

Personal

Basic · Free

Household

Essential · $5/month

Community

Professional · $20/month

Company

Independent subscription

Illustrative Book home interface. Each Book exposes only its own commercial options.

Users shall not be overwhelmed with every Vimbai subscription during initial onboarding.

### 32\. Data portability and subscription expiration

```text
src/portability/
├── mod.rs
├── export/
│   ├── mod.rs
│   ├── local_export.rs
│   ├── managed_export.rs
│   ├── export_manifest.rs
│   └── integrity_verification.rs
├── import/
│   ├── mod.rs
│   ├── import_request.rs
│   ├── validation.rs
│   └── restoration.rs
├── downgrade/
│   ├── mod.rs
│   ├── migration.rs
│   ├── premium_data.rs
│   ├── capability_restriction.rs
│   └── verification.rs
├── retention/
│   ├── mod.rs
│   ├── retention_policy.rs
│   ├── recovery_window.rs
│   ├── deletion.rs
│   └── deletion_evidence.rs
└── ownership.rs
```

Subscription expiration must never destroy posted accounting records.

Personal users shall fall back to Basic when no paid entitlement remains.

For paid-only Books, the proposed fallback is read-only access, backup and export, with new commercial operations suspended until reactivation.

Managed storage retention periods must be explicitly configured and disclosed before purchase.

### 33\. Security subsystem

```text
src/security/
├── mod.rs
├── authentication_binding.rs
├── authorization_binding.rs
├── tenant_isolation.rs
├── book_binding.rs
├── integrity.rs
├── threat_model.rs
├── cryptography/
│   ├── mod.rs
│   ├── signing.rs
│   ├── verification.rs
│   ├── key_binding.rs
│   └── rotation.rs
├── fraud/
│   ├── mod.rs
│   ├── trial_abuse.rs
│   ├── payment_fraud.rs
│   ├── referral_abuse.rs
│   ├── entitlement_fraud.rs
│   └── detection.rs
├── protection/
│   ├── mod.rs
│   ├── replay_protection.rs
│   ├── tamper_detection.rs
│   ├── request_validation.rs
│   ├── rate_policy.rs
│   └── secret_binding.rs
└── incidents/
    ├── mod.rs
    ├── detection.rs
    ├── containment.rs
    ├── revocation.rs
    ├── recovery.rs
    └── evidence.rs
```

These modules shall implement commercial-specific security policies and integrations, not a second cryptographic or identity authority.

### Threat coverage

| Threat                       | Required defence                                     |
| ---------------------------- | ---------------------------------------------------- |
| Forged subscriptions         | Authoritative signed entitlement evidence            |
| Payment callback forgery     | Signature verification and provider reconciliation   |
| Duplicate payment requests   | Idempotency and uniqueness constraints               |
| Cross-Book entitlement theft | Strict Book and tenant binding                       |
| Catalogue tampering          | Signed versioned catalogues                          |
| Trial clock manipulation     | Trusted time evidence and bounded offline leases     |
| Privilege escalation         | Independent RBAC/ABAC enforcement                    |
| Referral abuse               | Eligibility and reward verification                  |
| Resource exhaustion          | Admission control and dynamic resource policies      |
| Compromised administrators   | Separation of duties and audit evidence              |
| Signing key compromise       | Rotation, revocation and recovery procedures         |
| Malicious profiles           | Schema validation, trusted publication and isolation |

### 34\. Concurrency subsystem

```text
src/concurrency/
├── mod.rs
├── transaction_boundary.rs
├── optimistic_control.rs
├── version_conflict.rs
├── atomic_transition.rs
├── duplicate_prevention.rs
├── coordination.rs
├── fencing.rs
├── reservation.rs
├── ordering.rs
└── conflict_resolution.rs
```

Concurrent operations must not produce duplicate subscriptions, duplicate charges, contradictory entitlement states or oversubscribed resource reservations.

External payment requests cannot generally participate in a single database transaction. The engine must use durable intents, idempotency keys, transactional outboxes and reconciliation to resolve uncertain outcomes.

### 35\. Resilience subsystem

```text
src/resilience/
├── mod.rs
├── retry.rs
├── backoff.rs
├── timeout_policy.rs
├── circuit_breaker.rs
├── bulkhead.rs
├── degraded_mode.rs
├── failover.rs
├── checkpoint.rs
├── recovery/
│   ├── mod.rs
│   ├── subscription_recovery.rs
│   ├── payment_recovery.rs
│   ├── entitlement_recovery.rs
│   ├── resource_recovery.rs
│   └── catalogue_recovery.rs
└── disaster_recovery/
    ├── mod.rs
    ├── backup.rs
    ├── restoration.rs
    ├── verification.rs
    └── recovery_plan.rs
```

### Failure behaviour

| Failure                          | Required response                                  |
| -------------------------------- | -------------------------------------------------- |
| Payment provider unavailable     | Preserve payment intent and reconcile later        |
| Monetization server unavailable  | Continue valid offline operations                  |
| Catalogue unavailable            | Use last verified compatible catalogue             |
| Notification service unavailable | Queue notifications without blocking subscriptions |
| Community Book failure           | Isolate affected Book                              |
| Resource meter unavailable       | Prevent unaccounted managed consumption            |
| Invalid new Book profile         | Reject profile without disrupting existing Books   |
| Database failover                | Recover durable commercial state                   |
| Duplicate event delivery         | Deduplicate safely                                 |

The monetization service must not become a universal single point of failure for Vimbai.

### 36\. Persistence subsystem

```text
src/persistence/
├── mod.rs
├── repository_contracts.rs
├── transaction.rs
├── schema.rs
├── migrations.rs
├── encryption_binding.rs
├── repositories/
│   ├── mod.rs
│   ├── profiles.rs
│   ├── catalogues.rs
│   ├── subscriptions.rs
│   ├── trials.rs
│   ├── entitlements.rs
│   ├── invoices.rs
│   ├── payments.rs
│   ├── resources.rs
│   ├── usage.rs
│   └── agreements.rs
├── messaging/
│   ├── mod.rs
│   ├── outbox.rs
│   ├── inbox.rs
│   └── checkpoints.rs
└── adapters/
    ├── mod.rs
    ├── local.rs
    ├── server.rs
    └── shared_database.rs
```

Database implementations must reuse the existing database adapter boundaries rather than introduce independent database authorities.

The logical persistence model must support versioned catalogues, commercial agreements, subscriptions, trial evidence, payment intents, entitlement grants, resource reservations, usage measurements and audit references.

### 37\. Events and notifications

```text
src/events/
├── mod.rs
├── envelope.rs
├── publisher.rs
├── consumer.rs
├── schema_version.rs
├── ordering.rs
├── replay.rs
├── dead_letter.rs
└── commercial_events/
    ├── mod.rs
    ├── catalogue.rs
    ├── subscription.rs
    ├── trial.rs
    ├── entitlement.rs
    ├── billing.rs
    ├── payment.rs
    ├── resource.rs
    └── profile.rs

src/notifications/
├── mod.rs
├── preferences.rs
├── trial_expiry.rs
├── renewal.rs
├── payment_failure.rs
├── price_change.rs
├── usage_threshold.rs
├── downgrade.rs
├── cancellation.rs
└── delivery.rs
```

The existing platform events and notifications infrastructure shall remain authoritative for transport and delivery.

Commercial event examples include `SubscriptionActivated`, `TrialExpired`, `EntitlementRevoked`, `PaymentVerified`, `CataloguePublished` and `BookProfileRegistered`.

### 38\. Compliance subsystem

```text
src/compliance/
├── mod.rs
├── jurisdiction.rs
├── availability.rs
├── consumer_rights.rs
├── privacy.rs
├── data_residency.rs
├── subscription_rules.rs
├── cancellation_rules.rs
├── taxation.rs
├── platform_rules.rs
├── minors.rs
├── accessibility.rs
├── evidence.rs
└── policy_registry.rs
```

Jurisdictional requirements must be independently configurable and must not require modifications to the universal subscription engine.

Global availability remains subject to applicable laws, provider availability and deployment requirements.

### 39\. Audit and observability

```text
src/audit/
├── mod.rs
├── audit_event.rs
├── audit_writer.rs
├── integrity_binding.rs
├── decision_evidence.rs
├── verification.rs
├── retention.rs
└── export.rs

src/observability/
├── mod.rs
├── metrics.rs
├── tracing.rs
├── diagnostics.rs
├── health.rs
├── alerts.rs
├── privacy_filter.rs
└── correlation.rs
```

Every commercial decision should be explainable through its Book scope, profile version, catalogue version, policy version, relevant payment evidence and entitlement decision.

Observability must not expose private financial records, payment credentials or authentication secrets.

### 40\. Commercial metrics

```text
src/commercial_metrics/
├── mod.rs
├── subscriptions/
│   ├── mod.rs
│   ├── active.rs
│   ├── new.rs
│   ├── churn.rs
│   └── retention.rs
├── conversion/
│   ├── mod.rs
│   ├── free_to_paid.rs
│   ├── trial_to_paid.rs
│   ├── upgrade.rs
│   └── downgrade.rs
├── revenue/
│   ├── mod.rs
│   ├── recurring_revenue.rs
│   ├── recognised_revenue.rs
│   ├── refunds.rs
│   └── revenue_by_book.rs
├── economics/
│   ├── mod.rs
│   ├── acquisition_cost.rs
│   ├── lifetime_value.rs
│   ├── resource_cost.rs
│   ├── gross_margin.rs
│   └── contribution_margin.rs
├── aggregation.rs
└── privacy.rs
```

Commercial analytics shall measure Vimbai's business performance, not inspect the private financial performance of customer Books.

Completely offline Personal users cannot necessarily be counted accurately without voluntary reporting.

### 41\. Commercial administration

```text
src/administration/
├── mod.rs
├── catalogue_management.rs
├── profile_management.rs
├── subscription_management.rs
├── resource_management.rs
├── promotion_management.rs
├── refund_management.rs
├── dispute_management.rs
├── approvals/
│   ├── mod.rs
│   ├── proposal.rs
│   ├── approval.rs
│   ├── separation_of_duties.rs
│   └── publication.rs
├── emergency/
│   ├── mod.rs
│   ├── suspend_sales.rs
│   ├── revoke_profile.rs
│   ├── provider_isolation.rs
│   └── recovery.rs
└── audit.rs
```

Authorised commercial administrators must be able to introduce plans, update prices, configure allowances, activate new Book profiles and manage promotions without modifying financial domain implementations.

High-impact commercial changes must support approval workflows, versioning and rollback.

### 42\. Interfaces and integration

```text
src/interfaces/
├── mod.rs
├── commands.rs
├── queries.rs
├── requests.rs
├── responses.rs
├── error_mapping.rs
├── versioning.rs
├── local/
│   ├── mod.rs
│   ├── subscription_status.rs
│   ├── capability_check.rs
│   ├── catalogue_reader.rs
│   └── offline_entitlement.rs
├── remote/
│   ├── mod.rs
│   ├── catalogue.rs
│   ├── subscription.rs
│   ├── checkout.rs
│   ├── trial.rs
│   ├── billing.rs
│   ├── usage.rs
│   └── administration.rs
└── extension/
    ├── mod.rs
    ├── profile_registration.rs
    ├── capability_registration.rs
    └── contract_validation.rs

src/integration/
├── mod.rs
├── common.rs
├── application.rs
├── identity.rs
├── tenancy.rs
├── rbac.rs
├── abac.rs
├── security.rs
├── payments.rs
├── invoicing.rs
├── ledger.rs
├── database.rs
├── events.rs
├── notifications.rs
├── webhooks.rs
├── offline_sync.rs
├── documents.rs
├── audit.rs
├── gateway.rs
├── budgeting.rs
├── analytics.rs
├── automation.rs
└── reporting.rs
```

### Repository integration boundaries

| Existing component           | Integration responsibility                  |
| ---------------------------- | ------------------------------------------- |
| common                       | Shared identifiers and monetary foundations |
| platform/identity            | Authenticated identities                    |
| platform/tenancy             | Tenant and Book isolation contracts         |
| platform/access-control/rbac | Role-based authorisation                    |
| platform/access-control/abac | Attribute-based authorisation               |
| domains/security             | Security authority and protections          |
| domains/payments             | Existing payment-domain contracts           |
| domains/invoicing            | Applicable invoicing contracts              |
| kernel/ledger-core           | Accounting invariants                       |
| kernel/ledger-services       | Ledger operations                           |
| platform/offline-sync        | Synchronisation infrastructure              |
| platform/events              | Event transport                             |
| platform/notifications       | Notification delivery                       |
| adapters/database            | Persistence infrastructure                  |
| application                  | Application-level orchestration             |
| adapters/gateway             | External interface integration              |

These are proposed integration relationships based on the verified crate inventory. Exact APIs and permitted dependency directions still require source-level verification.

### 43\. Configuration structure

```text
configuration/
├── README.md
├── registry/
│   ├── registry.toml
│   ├── trusted_publishers.toml
│   └── compatibility.toml
├── profiles/
│   ├── personal/
│   │   ├── manifest.toml
│   │   ├── catalogue.toml
│   │   ├── capabilities.toml
│   │   ├── trial_policy.toml
│   │   ├── expiration_policy.toml
│   │   ├── resources.toml
│   │   └── plans/
│   │       ├── basic.toml
│   │       ├── essential.toml
│   │       ├── standard.toml
│   │       ├── professional.toml
│   │       ├── advanced.toml
│   │       ├── executive.toml
│   │       ├── private.toml
│   │       ├── private_plus.toml
│   │       ├── private_elite.toml
│   │       └── bespoke.toml
│   ├── household/
│   ├── community/
│   ├── sole_trader/
│   ├── partnership/
│   ├── company/
│   ├── nonprofit/
│   └── cooperative/
├── policies/
│   ├── consumer_protection.toml
│   ├── renewals.toml
│   ├── refunds.toml
│   ├── offline_entitlements.toml
│   ├── resource_admission.toml
│   ├── security.toml
│   └── retention.toml
├── pricing/
│   ├── currencies.toml
│   ├── regional/
│   ├── taxes/
│   └── negotiated/
├── deployments/
│   ├── managed.toml
│   ├── self_hosted.toml
│   ├── sovereign.toml
│   └── disconnected.toml
└── schemas/
    ├── profile.schema.json
    ├── catalogue.schema.json
    ├── plan.schema.json
    ├── capability.schema.json
    ├── trial.schema.json
    ├── pricing.schema.json
    └── resource.schema.json
```

Each Book profile directory shall contain its own manifest, catalogue, capabilities, trial policy, expiration policy, resources and independently configurable plans.

Production configurations must be validated, approved and authenticated before activation.

### 44\. Machine-readable contracts

```text
contracts/
├── README.md
├── registry/
│   ├── profile.schema.json
│   ├── registration.schema.json
│   └── compatibility.schema.json
├── catalogue/
│   ├── catalogue.schema.json
│   ├── plan.schema.json
│   └── capability.schema.json
├── commercial/
│   ├── subscription.schema.json
│   ├── trial.schema.json
│   ├── agreement.schema.json
│   └── quotation.schema.json
├── entitlement/
│   ├── entitlement.schema.json
│   ├── claims.schema.json
│   └── decision.schema.json
├── billing/
│   ├── invoice.schema.json
│   ├── payment.schema.json
│   └── refund.schema.json
├── resources/
│   ├── allowance.schema.json
│   ├── reservation.schema.json
│   └── usage.schema.json
└── events/
    ├── envelope.schema.json
    ├── commercial_event.schema.json
    └── audit_event.schema.json
```

Configuration schemas and public contracts must have distinct responsibilities or share a generated authoritative schema where appropriate. Duplicate manually maintained definitions must be avoided.

### 45\. Adding a new Book without rewriting monetization

Suppose Vimbai introduces Government in the future.

The required monetization additions would be limited to:

```text
src/profiles/government/
configuration/profiles/government/
docs/components/profiles/government/
tests/profiles/government/
```

If Government uses only existing declarative capabilities and policies, executable profile source files may not even be necessary.

### Example profile manifest

```toml
schema_version = "1"
profile_id = "vimbai.government"
profile_version = "1.0.0"
book_type = "government"

[commercial]
catalogue = "catalogue.toml"
capabilities = "capabilities.toml"
resources = "resources.toml"

[policies]
trial = "trial_policy.toml"
expiration = "expiration_policy.toml"

[compatibility]
contract_version = "1"
```

### Extension workflow

* Define the new Book's authoritative identity and domain capabilities.

* Create its independent monetization profile.

* Configure its prices, plans, trials and resource allowances.

* Map its capabilities to the universal entitlement contract.

* Validate and authenticate the profile package.

* Register the profile through the universal registry.

* Run the standard profile conformance tests.

* Activate the profile and expose its catalogue within the new Book.

### Components that must remain unchanged

| Universal subsystem             | Rewrite required? |
| ------------------------------- | ----------------- |
| Subscription engine             | No                |
| Billing engine                  | No                |
| Trial engine                    | No                |
| Entitlement engine              | No                |
| Payment processing              | No                |
| Resource metering               | No                |
| Commercial audit                | No                |
| Existing Personal profile       | No                |
| Existing Household profile      | No                |
| Existing Community profile      | No                |
| Existing customer subscriptions | No                |
| Universal database schema       | Normally no       |

A new Book may require genuinely new domain capabilities or a new reusable commercial mechanism. That is an explicit contract evolution, not a reason to duplicate or rewrite the entire monetization crate.

### 46\. Testing structure

```text
tests/
├── common/
│   ├── mod.rs
│   ├── fixtures.rs
│   ├── fake_clock.rs
│   ├── fake_payment_provider.rs
│   └── test_profiles.rs
├── unit/
│   ├── foundation.rs
│   ├── registry.rs
│   ├── catalogue.rs
│   ├── pricing.rs
│   ├── policy.rs
│   ├── subscriptions.rs
│   ├── trials.rs
│   ├── entitlements.rs
│   ├── billing.rs
│   └── metering.rs
├── profiles/
│   ├── personal/
│   │   ├── basic.rs
│   │   ├── essential.rs
│   │   ├── premium.rs
│   │   ├── trial_policy.rs
│   │   ├── cloud_restrictions.rs
│   │   └── downgrade.rs
│   ├── household/
│   ├── community/
│   │   ├── identity_requirement.rs
│   │   ├── global_membership.rs
│   │   ├── member_isolation.rs
│   │   ├── subscription_scope.rs
│   │   └── trial_policy.rs
│   ├── sole_trader/
│   ├── partnership/
│   ├── company/
│   ├── nonprofit/
│   └── cooperative/
├── conformance/
│   ├── profile_contract.rs
│   ├── provider_contract.rs
│   ├── repository_contract.rs
│   ├── capability_contract.rs
│   └── event_contract.rs
├── integration/
│   ├── identity.rs
│   ├── tenancy.rs
│   ├── authorization.rs
│   ├── payments.rs
│   ├── ledger.rs
│   ├── storage.rs
│   └── offline_sync.rs
├── end_to_end/
│   ├── subscription_purchase.rs
│   ├── subscription_renewal.rs
│   ├── trial_conversion.rs
│   ├── trial_expiration.rs
│   ├── upgrade.rs
│   ├── downgrade.rs
│   ├── cancellation.rs
│   ├── refund.rs
│   └── self_hosted_activation.rs
├── extensibility/
│   ├── register_unknown_book.rs
│   ├── activate_new_profile.rs
│   ├── profile_isolation.rs
│   ├── profile_rollback.rs
│   └── existing_books_unchanged.rs
├── security/
│   ├── forged_entitlements.rs
│   ├── cross_book_access.rs
│   ├── webhook_forgery.rs
│   ├── catalogue_tampering.rs
│   ├── replay_attacks.rs
│   └── clock_manipulation.rs
├── concurrency/
│   ├── duplicate_purchase.rs
│   ├── concurrent_upgrade.rs
│   ├── concurrent_renewal.rs
│   ├── resource_reservation.rs
│   └── event_ordering.rs
├── resilience/
│   ├── provider_failure.rs
│   ├── database_failure.rs
│   ├── network_partition.rs
│   ├── catalogue_failure.rs
│   └── recovery.rs
├── property/
│   ├── monetary_invariants.rs
│   ├── state_transitions.rs
│   ├── entitlement_invariants.rs
│   └── profile_compatibility.rs
└── performance/
    ├── subscription_scale.rs
    ├── entitlement_throughput.rs
    ├── catalogue_resolution.rs
    └── distributed_metering.rs
```

Test harness entry points and workspace placement must follow Vimbai's existing Cargo and integration-test conventions.

### Additional verification

```text
benches/
├── entitlement_evaluation.rs
├── catalogue_resolution.rs
├── billing_calculation.rs
├── profile_registration.rs
└── metering.rs

fuzz/
├── Cargo.toml
└── fuzz_targets/
    ├── profile_manifest.rs
    ├── catalogue_parser.rs
    ├── entitlement_token.rs
    ├── payment_webhook.rs
    ├── subscription_transition.rs
    └── usage_event.rs
```

### 47\. Documentation structure

Every subsystem, nested directory and implementation file shall have a corresponding design contract.

```text
docs/
├── README.md
├── DESIGN.md
├── REQUIREMENTS.md
├── INVARIANTS.md
├── ARCHITECTURE.md
├── DEPENDENCY-RULES.md
├── INTEGRATION.md
├── EXTENSIBILITY.md
├── BOOK-PROFILE-SPECIFICATION.md
├── COMMERCIAL-POLICY.md
├── FEATURE-MATRIX.md
├── SECURITY.md
├── THREAT-MODEL.md
├── CONCURRENCY.md
├── RESILIENCE.md
├── OFFLINE-OPERATION.md
├── SELF-HOSTING.md
├── DATA-PORTABILITY.md
├── COMPLIANCE.md
├── TESTING.md
├── PERFORMANCE.md
├── OPERATIONS.md
├── RECOVERY.md
├── MIGRATION.md
├── IMPLEMENTATION-ORDER.md
├── TRACEABILITY.md
├── ACCEPTANCE-CRITERIA.md
├── DECISION-REGISTER.md
├── adr/
│   ├── ADR-001-UNIVERSAL-ENGINE.md
│   ├── ADR-002-BOOK-PROFILE-REGISTRY.md
│   ├── ADR-003-BOOK-SCOPED-SUBSCRIPTIONS.md
│   ├── ADR-004-DYNAMIC-PRICING.md
│   ├── ADR-005-PERMANENT-PERSONAL-BASIC.md
│   ├── ADR-006-PLAN-SPECIFIC-TRIALS.md
│   ├── ADR-007-NO-FREE-MANAGED-STORAGE.md
│   ├── ADR-008-COMMERCIAL-AUTHORIZATION.md
│   ├── ADR-009-OFFLINE-ENTITLEMENTS.md
│   ├── ADR-010-EXTERNAL-PAYMENT-PROVIDERS.md
│   ├── ADR-011-DATA-PORTABILITY.md
│   ├── ADR-012-GLOBAL-COMMUNITY-MEMBERSHIP.md
│   ├── ADR-013-SELF-HOSTED-LICENSING.md
│   └── ADR-014-PROFILE-COMPATIBILITY.md
└── components/
    ├── foundation/
    ├── registry/
    ├── catalogue/
    ├── profiles/
    ├── capabilities/
    ├── pricing/
    ├── policy/
    ├── subscriptions/
    ├── trials/
    ├── entitlements/
    ├── billing/
    ├── payments/
    ├── resources/
    ├── metering/
    ├── promotions/
    ├── referrals/
    ├── sponsorship/
    ├── licensing/
    ├── distribution/
    ├── conversion/
    ├── portability/
    ├── security/
    ├── concurrency/
    ├── resilience/
    ├── persistence/
    ├── events/
    ├── notifications/
    ├── compliance/
    ├── audit/
    ├── observability/
    ├── commercial_metrics/
    ├── administration/
    ├── interfaces/
    └── integration/
```

The final documentation location and naming must be reconciled with the repository-wide documentation authority to avoid maintaining two competing design hierarchies.

### 47.1 Per-file design requirements

Every implementation file's design document shall specify:

| Section              | Required content                               |
| -------------------- | ---------------------------------------------- |
| Identity             | File path, component and version               |
| Purpose              | Exact responsibility                           |
| Authority            | Authoritative inputs and owned decisions       |
| Non-responsibilities | Explicit architectural boundaries              |
| Dependencies         | Permitted incoming and outgoing dependencies   |
| Public contracts     | Types, traits, functions and schemas           |
| Internal behaviour   | Algorithms and processing rules                |
| Invariants           | Conditions that must always hold               |
| Validation           | Input and output validation                    |
| Errors               | Typed failure conditions                       |
| Security             | Threats and required controls                  |
| Privacy              | Data classification and handling               |
| Concurrency          | Atomicity, ordering and conflict handling      |
| Resilience           | Failure and recovery behaviour                 |
| Offline behaviour    | Disconnected execution requirements            |
| Persistence          | Durable state and transaction boundaries       |
| Integration          | Exact neighbouring components                  |
| Configuration        | Dynamic configuration authority                |
| Observability        | Metrics, traces and diagnostics                |
| Performance          | Resource and scalability expectations          |
| Compatibility        | Versioning and migration                       |
| Testing              | Unit, integration and conformance requirements |
| Hard-coding audit    | Prohibited fixed limits and assumptions        |
| Acceptance criteria  | Objective completion evidence                  |
| Freeze criteria      | Requirements before implementation approval    |

### 48\. Mandatory acceptance criteria

| ID     | Acceptance requirement                                                           |
| ------ | -------------------------------------------------------------------------------- |
| AC-001 | Register a previously unknown Book profile without changing the universal engine |
| AC-002 | Existing Book subscriptions remain unchanged after new profile registration      |
| AC-003 | Reject incompatible profile versions                                             |
| AC-004 | Reject tampered commercial catalogues                                            |
| AC-005 | Personal Basic remains permanently available                                     |
| AC-006 | Personal Basic cannot consume Vimbai-managed cloud storage                       |
| AC-007 | Personal Basic cannot access budgeting                                           |
| AC-008 | Personal Basic cannot access financial analysis                                  |
| AC-009 | Personal $3 cannot activate a trial                                              |
| AC-010 | Eligible Personal $5+ plans support seven-day trials                             |
| AC-011 | Users can skip eligible trials                                                   |
| AC-012 | Trial expiration does not silently charge users                                  |
| AC-013 | Community active membership requires Vimbai identity                             |
| AC-014 | International Community members can participate                                  |
| AC-015 | Community membership does not unlock paid Personal capabilities                  |
| AC-016 | Subscription grants cannot bypass RBAC/ABAC                                      |
| AC-017 | Duplicate payment events do not duplicate charges                                |
| AC-018 | Concurrent renewals do not duplicate subscriptions                               |
| AC-019 | Resource reservations remain consistent under concurrency                        |
| AC-020 | Payment-provider failure does not corrupt Book records                           |
| AC-021 | Valid offline entitlements remain independently verifiable                       |
| AC-022 | Personal Basic works without a commercial server                                 |
| AC-023 | Cancellation preserves historical accounting records                             |
| AC-024 | Legitimate export remains available after expiration                             |
| AC-025 | Price changes preserve existing contractual agreements                           |
| AC-026 | Failed catalogue activation can be rolled back                                   |
| AC-027 | Managed infrastructure usage is attributable to the correct Book                 |
| AC-028 | Self-hosted licensing supports disconnected deployments                          |
| AC-029 | Invalid Book profiles cannot disrupt unrelated Books                             |
| AC-030 | Financial calculations use exact decimal arithmetic                              |
| AC-031 | No arbitrary hard-coded membership or Book-type limits                           |
| AC-032 | Commercial administration produces audit evidence                                |
| AC-033 | Subscription discovery remains Book-specific                                     |
| AC-034 | Security protections remain independent of subscription tier                     |
| AC-035 | Existing financial-domain authorities are not duplicated                         |
| AC-036 | Every implementation file has an approved design contract                        |
| AC-037 | Dependency rules are mechanically enforced                                       |
| AC-038 | New Book profiles pass universal conformance tests                               |
| AC-039 | Disaster recovery preserves committed commercial records                         |
| AC-040 | No unresolved critical security defects before production release                |

### 49\. Implementation order

The crate should be developed from independent foundations toward dependent components.

| Stage | Components                                        |
| ----- | ------------------------------------------------- |
| 0     | Complete repository and AGENTS.md reconciliation  |
| 1     | Foundation types and contracts                    |
| 2     | Registry and extension architecture               |
| 3     | Catalogue and capability registry                 |
| 4     | Pricing and policy engine                         |
| 5     | Subscription lifecycle                            |
| 6     | Universal trial engine                            |
| 7     | Entitlement authority and offline verification    |
| 8     | Billing and payment integration                   |
| 9     | Resources and metering                            |
| 10    | Personal profile                                  |
| 11    | Household profile                                 |
| 12    | Community profile                                 |
| 13    | Sole Trader profile                               |
| 14    | Partnership profile                               |
| 15    | Company profile                                   |
| 16    | Nonprofit profile                                 |
| 17    | Cooperative profile                               |
| 18    | Licensing and self-hosting                        |
| 19    | Promotions, referrals and sponsorship             |
| 20    | Distribution and commercial administration        |
| 21    | Book-specific user interfaces                     |
| 22    | Security, concurrency and resilience verification |
| 23    | End-to-end integration                            |
| 24    | Production readiness and architectural freeze     |

Security, concurrency, resilience and documentation requirements must be implemented throughout every stage, rather than postponed until Stage 22.

### 50\. Commercial revenue simulator

The architecture allows each Book to generate independent recurring revenue.

### Vimbai recurring revenue model

Book type

Paying Books

Avg. $/month

Personal

Household

Community

Sole Trader

Partnership

Company

Nonprofit

Cooperative

Monthly recurring revenue

Annualised recurring revenue

Personal

Household

Community

Sole Trader

Partnership

Company

Nonprofit

Cooperative

Illustrative assumptions, not approved pricing or revenue forecasts. Excludes expenses, taxes, refunds and payment fees.

### 51\. Final architectural constitution

The following rules should become permanent monetization architectural requirements:

* There shall be one universal monetization engine.

* No Book shall own a duplicate subscription engine.

* No Book shall own a duplicate billing engine.

* Every Book shall have an independently extensible commercial profile.

* New Book types shall not require modifications to existing Book profiles.

* Prices and subscription plans shall not be hard-coded into the engine.

* Commercial entitlements shall remain separate from security permissions.

* Every subscription shall have an explicit commercial scope.

* Every financial record shall remain protected regardless of subscription status.

* No customer Book shall depend on the commercial availability of unrelated Books.

* No arbitrary capacity limits shall be embedded into the architecture.

* All commercial contracts shall be versioned and verifiable.

* All managed resource consumption shall be governed by explicit policies.

* All Book profiles shall pass universal conformance tests.

* Vimbai shall remain extensible to future Book types without architectural reconstruction.

### 52\. Design status and outstanding decisions

| Item                                                 | Status        |
| ---------------------------------------------------- | ------------- |
| Universal monetization architecture                  | Proposed      |
| Existing Rust workspace inspection                   | Completed     |
| Existing crate directory inventory                   | Completed     |
| Standalone monetization crate absence from workspace | Verified      |
| Personal pricing ladder                              | Established   |
| Personal Basic restrictions                          | Established   |
| Personal $3 trial exclusion                          | Established   |
| Personal higher-tier trials                          | Established   |
| Community mandatory Vimbai identity                  | Established   |
| Global Community membership                          | Established   |
| Household pricing                                    | Proposed      |
| Community pricing                                    | Proposed      |
| Remaining Book prices                                | Pending       |
| Resource allowances                                  | Pending       |
| Self-hosted commercial terms                         | Pending       |
| Full AGENTS.md inspection                            | Incomplete    |
| Existing source-level integration audit              | Incomplete    |
| File-level design contracts                          | Pending       |
| Repository modification                              | Not performed |

Repository verification limitation: I successfully inspected the actual workspace manifest and the complete Rust crate directory inventory. However, I could not complete the full repository source inspection or retrieve the complete AGENTS.md during this session. Consequently, the proposed directory placement, integration contracts and documentation structure must not yet be treated as implementation-frozen.

The central design decision is that Vimbai's monetization crate becomes a permanent, reusable commercial platform. Personal, Household, Community, Company and every future Book become independently registered consumers of that platform rather than separate monetization systems.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:73](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L73).

Observed source: Pinned master explicitly says existing responsibilities must be reconciled before introducing new authorities; exact pinned directory is design only and archived amendment retains distinct commercial scope.

Required boundary: Catalogue, historical subscription, external payment observation and separately supplied entitlement-result references remain independent. Preserve six Book-specific plan identities, Personal Basic local-record continuity and no-trial rule for Essential, and original source editions. Reading or migration planning cannot grant access, activate entitlement, initiate payment or imply consent to charge. Existing source compatibility is not qualified merely by a local active label.

**File-specific proposed acceptance (NotRun):** Two synthetic profile subscription descriptors share plan nickname and price but belong to different Books and source editions; only one includes supplied external settlement/entitlement references, another only merchant active label. Reader shows distinct documentary coverage, leaves local records untouched, and does not grant access or charge.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns platform commerce, plan publication and entitlement issuance.

## Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

## Invariants

Revision 39 source observation at 2187ba166dcc (blob 98022f6628369bfd3ebfc76ac8c2a79b2a1db745): At the pin the directory contains design only; existing merchant subscription records are owned by Invoicing.
Proposed protected behavior: Register separate Book-scoped plans and activation receipts. Legacy merchant active status cannot activate platform access.

## Integration

```text
authorized commercial entitlements and capability resolution
   ↓
scoped entitlement and capability resolution
   ↓
authorized Book, service and domain consumers
```

## Scalability

No semantic limit is imposed on Book profiles, plan revisions or capability registrations. Use explicit memory and work budgets.

## Determinism

Freeze effective and recorded cuts, units, source versions and stable ordering.

## Resource safety

Use bounded native Safe Rust concurrency and no external waits under write locks.

## Errors

Distinguish unknown effect, stale revision, conflicting operation key, incomplete evidence and refusal.

## Serialization

Versioned scoped IDs and effective/revision cuts. Preserve exact decimal strings with their currency or time unit, and explicit missing and withheld states where applicable.

## Testing

Proposed acceptance IDs ME01, ME02, ME03, ME04, ME05, ME06, ME07, ME08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---




---

### Revision 39: Book-scoped subscriptions and offline grants

**Authority and catalogue.** Monetization/Capabilities are design directories at the pinned snapshot. Existing Invoicing manages what a Book sells, not Vimbai subscription rights. A platform offer key is (registry namespace, Book profile, immutable plan ID, revision); a quote pins authorizing party, target Book, price/currency, interval and its calendar/basis, approved terms, and inclusive start/exclusive expiration. Validate exact Money and canonical bytes against the offer before effect; unknown tier, absent provider evidence or changed quote does not mean free or paid. Do not publish illustrative prices or trial policies from compatibility tables. Use six profile IDs without folding them into five legacy sync codes. Personal Basic remains authorized local recordkeeping only, with no managed cloud, budgeting or financial analysis. Retain the master’s explicit no-trial rule for Personal Essential. Do not infer Hustle commercial policy from a proposed price.

**Lifecycle.** Quote, accepted order, verified external settlement and applied platform entitlement are separate. Free registration is explicit policy, never inferred from zero. Persist original qualified provider reference and currency, verify the amount and intended scope, deduplicate in an owner-scoped registry, then atomically append applied receipt, entitlement revision and outbox reference at activation. No Vimbai fund custody or transfer. Retry same operation/digest returns authorized receipt, changed bytes conflict, missing acknowledgement is Unknown until owner lookup. A refund/revocation is a separate effective event, not deleting subscription history. Apply in owner sequence; late messages cannot roll the revision back. Trial duration uses authoritative activation and versioned eligibility, not click time, device time or cross-Book reuse.

**Offline.** Cache an explicitly allowed grant only as a signed immutable envelope: issuer and verification key ID, subject including Book/profile/device binding as required, capability set, grant ID and revision, issued-at, not-before, expires-at, policy revision, and scope-bound replay rules. Trust qualified local time evidence bounded by last verified time and a boot-scoped monotonic elapsed clock; on rollback, reboot without qualified evidence, missing verification material, revoked epoch or unknown schema do not extend paid offline rights. Disconnected revocation cannot be instantaneous; bound stale use by policy expiry and require online checks for cloud or protected actions. Expiry/grace can suspend managed service, never erase authorized local data, enlarge local scope or fabricate access. Backup is not permission to reactivate grants or writers. Reconnect resolves original draft identity, current access and grant separately before sending effects.

**Migration.** Legacy API stays unchanged. Keep plan/source identifiers, amounts, status and audit visibility; map only with explicit qualified commercial evidence, not display names or local active labels. New receipts remain authoritative on fallback. Enable protected rollout only after ME01–ME11 pass against selected adapters and Book profiles. These cases are proposed and have not been run.

### Rev168: Monetization file-level implementation readiness

The pinned map contains 1,150 Rust paths. This overlay adds the remaining 1,150 colocated contracts and preserves original source and design content. [Acceptance and compatibility](MONETIZATION-ACCEPTANCE-168.md) documents the qualified boundary; new acceptance is NotRun. This area remains design-only. No source or workflow changed.
