//! Parity figures captured from the six Python services on canonical inputs.

use vimbai_common::Money;

use crate::buyout::{goodwill, settle, BuyoutRequest, GoodwillRequest, RemainingPartner};
use crate::combination::{acquire, AcquisitionRequest, IdentifiableAsset};
use crate::consolidation::{
    consolidate, consolidate_statement_from_json, ConsolidationRequest, IntercompanyTransaction,
    ParentFinancials, SubsidiaryFinancials,
};
use crate::impairment::{test as test_impairment, Cgu, ImpairmentRequest, TestMethod};
use crate::partnership::{allocate, Partner, PartnershipRequest};
use crate::pension::{calculate as pension, PensionRequest};

fn m(text: &str) -> Money {
    Money::parse(text).expect("an amount")
}

#[test]
fn partnership_allocation_matches_the_service() {
    let request = PartnershipRequest::new(
        "co",
        "2026",
        vec![
            Partner::new("p1", "A", m("200000"), m("60"))
                .with_salary(m("40000"))
                .with_drawings(m("30000")),
            Partner::new("p2", "B", m("100000"), m("40"))
                .with_salary(m("20000"))
                .with_drawings(m("10000")),
        ],
        m("300000"),
    )
    .at_rate(m("0.05"));

    let result = allocate(&request);
    assert_eq!(result.total_salary, m("60000"));
    assert_eq!(result.total_interest, m("15000"));
    assert_eq!(
        result.residual_profit,
        m("225000"),
        "profit less salaries and interest"
    );
    assert_eq!(result.total_profit_share, m("225000"));

    let first = &result.partner_accounts[0];
    assert_eq!(first.interest_on_capital, m("10000"));
    assert_eq!(first.profit_share, m("135000"));
    assert_eq!(first.closing_capital, m("355000"));
    assert_eq!(result.partner_accounts[1].closing_capital, m("205000"));
}

#[test]
fn a_loss_is_floored_and_the_partners_are_not_charged_it() {
    // preserved quirk: allocation never goes negative
    let request = PartnershipRequest::new(
        "co",
        "2026",
        vec![Partner::new("p1", "A", m("100000"), m("100"))],
        m("-50000"),
    )
    .at_rate(m("0.05"));
    let result = allocate(&request);
    assert_eq!(result.residual_profit, m("0"));
    assert_eq!(result.total_profit_share, m("0"));
    assert_eq!(result.loss_not_shared, m("55000"));
    // the interest is still credited, so capital rises on a losing year
    assert_eq!(result.partner_accounts[0].closing_capital, m("105000"));
}

#[test]
fn equal_split_when_no_shares_are_given() {
    let request = PartnershipRequest::new(
        "co",
        "2026",
        vec![
            Partner::new("p1", "A", m("0"), m("0")),
            Partner::new("p2", "B", m("0"), m("0")),
        ],
        m("100000"),
    )
    .at_rate(m("0"));
    let result = allocate(&request);
    assert_eq!(result.partner_accounts[0].profit_share, m("50000"));
    assert_eq!(result.partner_accounts[1].profit_share, m("50000"));
}

#[test]
fn retirement_settlement_matches_the_service() {
    let request = BuyoutRequest::new("co", "p1", "A", m("250000"), m("380000"))
        .owing(m("60000"), m("40000"), m("20000"))
        .with_remaining(vec![
            RemainingPartner::new("p2", "B", m("60")),
            RemainingPartner::new("p3", "C", m("40")),
        ]);

    let result = settle(&request);
    assert_eq!(result.total_payable, m("370000"));
    assert_eq!(result.difference, m("-10000"), "paid 10,000 above the dues");
    assert_eq!(
        result.gain_or_loss_on_retirement,
        m("10000"),
        "the mirror field"
    );
    assert_eq!(
        result.remaining_partner_adjustments[0]["capital_adjustment"],
        "-6000.00"
    );
    assert_eq!(
        result.remaining_partner_adjustments[1]["capital_adjustment"],
        "-4000.00"
    );
}

#[test]
fn super_profit_goodwill_matches_the_service() {
    let request = GoodwillRequest::new("co", m("150000"))
        .with_capital("p1", "A", m("60"), m("200000"))
        .with_capital("p2", "B", m("40"), m("100000"))
        .over_years(m("3"))
        .at_rate(m("0.15"));
    let result = goodwill(&request);
    assert_eq!(
        result.super_profit,
        m("105000"),
        "profit above a 15% return on 300,000"
    );
    assert_eq!(result.total_goodwill, m("315000"));
    assert_eq!(result.partner_goodwill_shares["p1"], "189000.00");
    assert_eq!(result.partner_goodwill_shares["p2"], "126000.00");
}

#[test]
fn acquisition_matches_the_service() {
    let request = AcquisitionRequest::new("co", "P", "S", m("1200000"))
        .with_assets(vec![
            IdentifiableAsset::tangible("PPE", m("900000")),
            IdentifiableAsset::intangible("Brand", m("200000")),
            IdentifiableAsset::liability("Debt", m("250000")),
        ])
        .with_consideration(m("100000"), m("80000"))
        .with_costs(m("50000"));

    let result = acquire(&request);
    assert_eq!(result.total_identifiable_assets, m("1100000"));
    assert_eq!(result.total_identifiable_liabilities, m("250000"));
    assert_eq!(result.net_identifiable_assets, m("850000"));
    assert_eq!(
        result.goodwill,
        m("530000"),
        "1,380,000 consideration less 850,000"
    );
    assert_eq!(result.bargain_purchase, m("0"));
    assert_eq!(
        result.purchase_price_allocation[0]["allocation_pct"],
        "81.8"
    );
    assert_eq!(
        result.purchase_price_allocation[1]["allocation_pct"],
        "18.2"
    );
    // the liability line is measured against total assets too, as before
    assert_eq!(
        result.purchase_price_allocation[2]["allocation_pct"],
        "22.7"
    );
    assert_eq!(result.purchase_price_allocation[3]["asset"], "Goodwill");
}

#[test]
fn a_bargain_purchase_reports_a_gain_instead_of_goodwill() {
    let request = AcquisitionRequest::new("co", "P", "S", m("500000"))
        .with_assets(vec![IdentifiableAsset::tangible("PPE", m("800000"))]);
    let result = acquire(&request);
    assert_eq!(result.goodwill, m("-300000"));
    assert_eq!(result.bargain_purchase, m("300000"));
    let last = result.purchase_price_allocation.last().unwrap();
    assert_eq!(last["asset"], "Bargain Purchase Gain");
}

#[test]
fn impairment_matches_the_service() {
    let request = ImpairmentRequest {
        company_id: "co".to_string(),
        fiscal_year: 2026,
        cgu: Cgu::new("c1", "North", m("1000000"))
            .with_goodwill(m("150000"))
            .with_recoverable(m("780000"), m("820000")),
        test_method: TestMethod::HigherOf,
    };
    let result = test_impairment(&request);
    assert_eq!(
        result.recoverable_amount,
        m("820000"),
        "higher of fair value and value in use"
    );
    assert_eq!(result.impairment_loss, m("180000"));
    assert_eq!(
        result.goodwill_impaired,
        m("150000"),
        "goodwill absorbs it first"
    );
    assert_eq!(result.other_assets_impaired, m("30000"));
    assert!(result.is_impaired);
    assert_eq!(result.post_impairment_carrying, m("820000"));
}

#[test]
fn an_impaired_unit_that_is_worth_more_reports_no_loss() {
    let request = ImpairmentRequest {
        company_id: "co".to_string(),
        fiscal_year: 2026,
        cgu: Cgu::new("c1", "South", m("500000"))
            .with_goodwill(m("50000"))
            .with_recoverable(m("600000"), m("700000")),
        test_method: TestMethod::ViuOnly,
    };
    let result = test_impairment(&request);
    assert_eq!(result.recoverable_amount, m("700000"), "value in use only");
    assert_eq!(result.impairment_loss, m("0"));
    assert!(!result.is_impaired);
    assert_eq!(result.goodwill_impaired, m("0"));
}

#[test]
fn pension_roll_forward_matches_the_service() {
    let request = PensionRequest::new("co", 2026, "Main", m("1000000"), m("800000"))
        .with_costs(m("60000"), m("50000"), m("10000"))
        .with_benefits(m("40000"))
        .with_actuarial(m("15000"))
        .with_assets(m("70000"), m("48000"), m("55000"));

    let result = pension(&request);
    assert_eq!(result.dbo_end, m("1095000"));
    assert_eq!(result.plan_assets_end, m("885000"));
    assert_eq!(result.funded_position, m("-210000"));
    assert_eq!(result.net_defined_benefit_liability, m("210000"));
    assert_eq!(
        result.net_interest,
        m("2000"),
        "interest cost less expected return"
    );
    // the promise grew by 15,000 and the plan earned 7,000 more than expected
    assert_eq!(result.remeasurements, m("8000"));
    // what the year added to the shortfall: 200,000 at the start, less what was paid in
    assert_eq!(
        m("200000")
            .plus(&result.total_pension_expense)
            .plus(&result.remeasurements)
            .minus(&m("70000")),
        result.net_defined_benefit_liability
    );
    assert_eq!(result.total_pension_expense, m("72000"));
    assert_eq!(result.balance_sheet_entry["defined_benefit_asset"], "0.00");
}

#[test]
fn a_return_of_nothing_is_not_a_return_nobody_sent() {
    let plan = PensionRequest::new("co", 2026, "Main", m("1000"), m("800"));
    let earned_nothing = pension(&plan.clone().with_assets(m("0"), m("48"), m("0")));
    assert_eq!(earned_nothing.plan_assets_end, m("800"));
    assert_eq!(earned_nothing.remeasurements, m("48"));
    assert!(!earned_nothing.actual_return_missing);

    let mut not_sent = plan;
    not_sent.expected_return = m("48");
    let not_sent = pension(&not_sent);
    assert_eq!(not_sent.plan_assets_end, m("848"));
    assert_eq!(not_sent.remeasurements, m("0"));
    assert!(not_sent.actual_return_missing);
}

#[test]
fn each_partner_earns_the_rate_agreed_for_that_partner() {
    let mut first = Partner::new("p1", "A", m("1000"), m("50"));
    first.interest_on_capital_rate = m("0.08");
    let second = Partner::new("p2", "B", m("1000"), m("50"));
    let result = allocate(&PartnershipRequest::new(
        "co",
        "2026",
        vec![first, second],
        m("180"),
    ));
    assert_eq!(result.partner_accounts[0].interest_on_capital, m("80"));
    assert_eq!(result.partner_accounts[1].interest_on_capital, m("0"));
    assert_eq!(result.residual_profit, m("100"));
}

#[test]
fn goodwill_can_be_paid_for_part_of_a_year() {
    let request = GoodwillRequest::new("co", m("150"))
        .with_capital("p1", "A", m("100"), m("1000"))
        .over_years(m("2.5"))
        .at_rate(m("0.1"));
    assert_eq!(goodwill(&request).total_goodwill, m("125"));
}

#[test]
fn a_surplus_is_reported_as_an_asset_never_a_negative_liability() {
    let request = PensionRequest::new("co", 2026, "Overfunded", m("500000"), m("900000"));
    let result = pension(&request);
    assert_eq!(result.net_defined_benefit_liability, m("0"));
    assert_eq!(
        result.balance_sheet_entry["defined_benefit_asset"],
        "400000.00"
    );
    assert_eq!(result.funded_position, m("400000"));
}

#[test]
fn consolidation_uses_the_callers_parent_figures() {
    // The service hardcoded the parent at 10m revenue / 1.5m profit / 50m assets
    // and invented a cash flow statement. Both are gone; the parent is an input.
    let request = ConsolidationRequest::new(
        "P",
        "2026",
        ParentFinancials::new(m("10000000"), m("1500000"), m("50000000"), m("30000000")),
    )
    .with_subsidiaries(vec![SubsidiaryFinancials::new(
        "s1",
        "S1",
        m("100"),
        m("2000000"),
        m("300000"),
        m("5000000"),
        m("2500000"),
    )
    .with_goodwill(m("100000"))])
    .with_intercompany(vec![IntercompanyTransaction::sale(
        "group sales",
        m("200000"),
    )]);

    let result = consolidate(&request);
    assert_eq!(
        result.consolidated_revenue["consolidated_revenue"],
        "11800000.00"
    );
    assert_eq!(
        result.consolidated_revenue["intercompany_sales_elimination"],
        "200000.00"
    );
    assert_eq!(
        result.consolidated_profit["attributable_to_parent"],
        "1800000.00"
    );
    assert_eq!(
        result.consolidated_balance_sheet["total_assets"],
        "55000000.00"
    );
    assert_eq!(
        result.consolidated_balance_sheet["total_equity"],
        "22500000.00"
    );
    assert_eq!(result.goodwill_recognized, "100000.00");
    assert_eq!(result.elimination_count, 1);
    // no fabricated cash flow statement is returned any more
    let as_json = serde_json::to_value(&result).unwrap();
    assert!(as_json.get("consolidated_cash_flow").is_none());
}

#[test]
fn the_outside_owners_share_the_whole_profit_of_their_company() {
    let request = ConsolidationRequest::new(
        "P",
        "2026",
        ParentFinancials::new(m("1000"), m("100"), m("5000"), m("2000")),
    )
    .with_subsidiaries(vec![SubsidiaryFinancials::new(
        "s1",
        "S1",
        m("60"),
        m("1000"),
        m("200"),
        m("3000"),
        m("1000"),
    )]);
    let result = consolidate(&request);
    assert_eq!(
        result.consolidated_revenue["subsidiary_revenues"]["s1"],
        "1000.00"
    );
    // 40% of the whole 200 is theirs. The parent has its own 100 and the other 120. Until 2026-12-26 they were given
    // 40% of 120.
    assert_eq!(result.consolidated_profit["nci_share"], "80.00");
    assert_eq!(
        result.consolidated_profit["attributable_to_parent"],
        "220.00"
    );
    assert_eq!(
        result.consolidated_balance_sheet["non_controlling_interests"],
        "800.00"
    );
}

#[test]
fn no_subsidiaries_means_no_nci() {
    let request = ConsolidationRequest::new(
        "P",
        "2026",
        ParentFinancials::new(m("1000"), m("100"), m("5000"), m("2000")),
    );
    let result = consolidate(&request);
    assert_eq!(
        result.consolidated_revenue["consolidated_revenue"],
        "1000.00"
    );
    assert_eq!(result.consolidated_profit["nci_share"], "0.00");
    assert_eq!(result.elimination_count, 0);
}

fn group(subsidiary: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "parent_company_id": "P", "period": "2026",
        "parent_financial_data": {"revenue": "1000.10", "profit": "100", "assets": "5000", "liabilities": "2000"},
        "subsidiaries": [{"subsidiary_id": "s1", "ownership_percentage": 80, "financial_data": subsidiary}],
    })
}

#[test]
fn nothing_is_made_up_for_a_figure_that_was_not_sent() {
    let body =
        group(serde_json::json!({"revenue": "500", "assets": "3000", "liabilities": "1000"}));
    let answer = consolidate_statement_from_json(&body).expect("consolidated");
    assert_eq!(
        answer["consolidated_revenue"]["consolidated_revenue"],
        "1500.10"
    );
    // the subsidiary's profit is not known, so the group's is not either
    let profit = &answer["consolidated_profit"];
    assert_eq!(profit["attributable_to_parent"], serde_json::Value::Null);
    assert_eq!(profit["parent_profit"], "100.00");
    assert_eq!(
        answer["missing_figures"],
        serde_json::json!([{"company": "s1", "figure": "profit"}])
    );
    let sheet = &answer["consolidated_balance_sheet"];
    assert_eq!(sheet["total_assets"], "8000.00");
    assert_eq!(sheet["non_controlling_interests"], "400.00");
    assert_eq!(answer["minority_interest"], "400.00");
    // no company sent these at all, so they are left out
    assert!(answer.get("consolidated_cash_flow").is_none());
    assert!(sheet.get("current_assets").is_none());
    assert!(profit.get("goodwill_amortization").is_none());
    assert!(answer.get("nci_at_fair_value").is_none());
}

#[test]
fn an_empty_request_has_no_figures_of_its_own() {
    let body = serde_json::json!({"parent_company_id": "P"});
    let answer = consolidate_statement_from_json(&body).expect("consolidated");
    let sheet = &answer["consolidated_balance_sheet"];
    assert_eq!(sheet["total_assets"], serde_json::Value::Null);
    assert_eq!(answer["missing_figures"].as_array().unwrap().len(), 4);
}

#[test]
fn the_cash_flow_and_the_split_are_added_up_from_the_companies() {
    let part = |sign: &str| {
        serde_json::json!({
            "revenue": 1, "profit": 1, "assets": 10, "liabilities": 5,
            "non_current_assets": 7, "current_assets": 3,
            "operating_activities": "100.01", "investing_activities": format!("{sign}40"),
            "financing_activities": 0, "effect_of_exchange_rate": 0,
        })
    };
    let mut body = group(part("-"));
    body["parent_financial_data"] = part("");
    let answer = consolidate_statement_from_json(&body).expect("consolidated");
    let flow = &answer["consolidated_cash_flow"];
    assert_eq!(flow["operating_activities"], "200.02");
    assert_eq!(flow["investing_activities"], "0.00");
    assert_eq!(flow["net_increase_in_cash"], "200.02");
    let sheet = &answer["consolidated_balance_sheet"];
    assert_eq!(sheet["non_current_assets"], "14.00");
    assert_eq!(sheet["current_assets"], "6.00");

    // one company without its cash flow leaves the group's unknown
    body["parent_financial_data"]
        .as_object_mut()
        .unwrap()
        .remove("financing_activities");
    let answer = consolidate_statement_from_json(&body).expect("consolidated");
    let flow = &answer["consolidated_cash_flow"];
    assert_eq!(flow["net_increase_in_cash"], serde_json::Value::Null);
    assert_eq!(flow["operating_activities"], "200.02");
}

#[test]
fn a_long_amount_keeps_its_cent_and_bad_input_is_refused() {
    let long = "123456789012345678901234.56";
    let figures = serde_json::json!({"revenue": 0, "profit": 0, "assets": long, "liabilities": 0});
    let mut body = group(figures);
    let answer = consolidate_statement_from_json(&body).expect("consolidated");
    assert_eq!(
        answer["consolidated_balance_sheet"]["total_assets"],
        "123456789012345678906234.56"
    );
    body["subsidiaries"][0]["financial_data"]["assets"] = serde_json::json!("1OO");
    assert!(consolidate_statement_from_json(&body).is_err());
    body["subsidiaries"][0]["financial_data"]["assets"] = serde_json::json!("100");
    body["subsidiaries"][0]["ownership_percentage"] = serde_json::json!(101);
    assert!(consolidate_statement_from_json(&body).is_err());
}

#[test]
fn the_shares_of_the_partners_add_up_to_the_profit() {
    let partner = |id: &str| Partner::new(id, id, m("0"), m("0"));
    let partners = vec![partner("a"), partner("b"), partner("c")];
    let result = allocate(&PartnershipRequest::new("co", "2026", partners, m("100")));
    assert_eq!(result.total_profit_share, m("100"));
    assert_eq!(result.partner_accounts[0].profit_share, m("33.34"));
    assert_eq!(result.partner_accounts[2].profit_share, m("33.33"));
}

#[test]
fn every_company_has_its_own_outside_percentage() {
    let company = |id: &str, owned, profit, equity| {
        serde_json::json!({"subsidiary_id": id, "ownership_percentage": owned, "revenue": 0,
                           "profit": profit, "assets": equity, "liabilities": 0})
    };
    let mut body = group(serde_json::json!({}));
    body["subsidiaries"] =
        serde_json::json!([company("a", 60, 1000, 5000), company("b", 100, 9000, 7000)]);
    let answer = consolidate_statement_from_json(&body).expect("consolidated");
    // an average of 20% would have given the outside owners 2,000 and 2,400
    let profit = &answer["consolidated_profit"];
    assert_eq!(profit["nci_share"], "400.00");
    assert_eq!(profit["attributable_to_parent"], "9700.00");
    let sheet = &answer["consolidated_balance_sheet"];
    assert_eq!(sheet["non_controlling_interests"], "2000.00");

    body["subsidiaries"][0]["non_controlling_interests_percentage"] = serde_json::json!(30);
    assert!(consolidate_statement_from_json(&body).is_err());
}
