//! Credit risk: composite rating, PD, LGD, EAD and expected loss.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use vimbai_common::money::two_places;
use vimbai_common::numeric::approximation::power;
use vimbai_common::numeric::fractions::Rational;
use vimbai_common::Money;

use crate::{budget, decimal, millionths, one_end, read};

fn term_loan() -> String {
    "term_loan".to_string()
}

fn one_year() -> Money {
    Money::from_i64(365)
}

fn usual_confidence() -> Money {
    millionths(950_000)
}

#[derive(Debug, Clone, Deserialize)]
pub struct Borrower {
    pub borrower_id: String,
    #[serde(default)]
    pub borrower_name: String,
    #[serde(default = "term_loan")]
    pub facility_type: String,
    pub total_exposure: Money,
    /// What is drawn. All of it when it was not sent.
    #[serde(default)]
    pub current_exposure: Option<Money>,
    #[serde(default)]
    pub undrawn_committed: Money,
    #[serde(default)]
    pub collateral_value: Money,
    #[serde(default)]
    pub guarantee_value: Money,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Financials {
    pub debt_to_equity: Money,
    pub interest_coverage: Money,
    pub current_ratio: Money,
    #[serde(default)]
    pub free_cash_flow: Money,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Qualitative {
    /// `positive`, `neutral`, `negative`.
    pub industry_outlook: String,
    /// `excellent`, `good`, `fair`, `poor`.
    pub management_quality: String,
    /// `leader`, `strong`, `average`, `weak`.
    pub market_position: String,
}

impl Default for Qualitative {
    fn default() -> Self {
        Qualitative {
            industry_outlook: "neutral".to_string(),
            management_quality: "fair".to_string(),
            market_position: "average".to_string(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreditRequest {
    pub borrower: Borrower,
    pub financials: Financials,
    #[serde(default)]
    pub qualitative: Option<Qualitative>,
    #[serde(default = "one_year")]
    pub credit_period_days: Money,
    /// What the loan earns in a year, as a part of one, such as 0.08.
    #[serde(default)]
    pub margin: Option<Money>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CreditRiskResponse {
    pub borrower_id: String,
    pub credit_rating: String,
    pub rating_grade: u8,
    pub pd_calculations: Value,
    pub lgd_calculations: Value,
    pub ead_calculations: Value,
    pub expected_loss_calculations: Value,
    #[serde(serialize_with = "two_places")]
    pub total_expected_loss: Money,
    /// In percent. Null when no margin was sent.
    pub risk_adjusted_return: Option<String>,
    pub recommendation: String,
    pub covenants_required: Vec<String>,
}

/// Financial score, out of 100.
///
/// Preserved: each of the four measures contributes at most 25, and the free cash
/// flow test compares against 20% of *total* exposure rather than the drawn
/// amount, so a large undrawn commitment makes the fourth quarter harder to earn.
pub fn financial_score(financials: &Financials, total_exposure: &Money) -> i64 {
    let above = |figure: &Money, steps: [(i64, i64); 3], otherwise: i64| {
        let reached = steps
            .iter()
            .find(|(more_than, _)| *figure > millionths(*more_than));
        reached.map_or(otherwise, |(_, points)| *points)
    };
    let debt = &financials.debt_to_equity;
    let debt = if *debt < Money::from_i64(1) {
        25
    } else if *debt < Money::from_i64(2) {
        20
    } else if *debt < Money::from_i64(3) {
        15
    } else {
        5
    };
    let coverage = [(5_000_000, 25), (3_000_000, 20), (1_500_000, 10)];
    let current = [(2_000_000, 25), (1_500_000, 20), (1_000_000, 10)];
    let cash = &financials.free_cash_flow;
    let cash = if *cash > total_exposure.times(&millionths(200_000)) {
        25
    } else if *cash > Money::zero() {
        15
    } else {
        0
    };
    debt + above(&financials.interest_coverage, coverage, 0)
        + above(&financials.current_ratio, current, 0)
        + cash
}

fn qualitative_score(qualitative: &Qualitative) -> i64 {
    let outlook = match qualitative.industry_outlook.as_str() {
        "positive" => 10,
        "negative" => -10,
        _ => 0,
    };
    let management = match qualitative.management_quality.as_str() {
        "excellent" => 15,
        "good" => 10,
        "poor" => -15,
        _ => 0,
    };
    let market = match qualitative.market_position.as_str() {
        "leader" => 15,
        "strong" => 10,
        "weak" => -10,
        _ => 0,
    };
    50 + outlook + management + market
}

/// Rating band, grade and one-year PD for a composite score.
pub fn rate(composite: &Money) -> (&'static str, u8, Money) {
    let bands = [
        (90, "AAA", 1, 100),
        (80, "AA", 2, 500),
        (70, "A", 3, 1_000),
        (60, "BBB", 4, 5_000),
        (50, "BB", 5, 20_000),
        (40, "B", 6, 50_000),
    ];
    let band = bands
        .iter()
        .find(|(least, ..)| *composite >= Money::from_i64(*least));
    match band {
        Some((_, rating, grade, pd)) => (rating, *grade, millionths(*pd)),
        None => ("CCC", 7, millionths(150_000)),
    }
}

/// Full analysis.
///
/// Preserved quirks: recovery is capped at 90% but has a floor of 10% only in the
/// zero-exposure case, so an unsecured loan recovers nothing.
///
/// The return needs the margin of the loan. Until 2026-12-26 it assumed 8%.
pub fn analyze(request: &CreditRequest) -> Result<CreditRiskResponse, String> {
    let borrower = &request.borrower;
    let current_exposure = borrower
        .current_exposure
        .as_ref()
        .unwrap_or(&borrower.total_exposure);
    let financial = financial_score(&request.financials, &borrower.total_exposure);
    let usual = Qualitative::default();
    let qualitative = qualitative_score(request.qualitative.as_ref().unwrap_or(&usual));
    // seven tenths and three tenths
    let composite = Money::from_i64(financial * 7 + qualitative * 3).over(&Money::from_i64(10));

    let (rating, grade, pd) = rate(&composite);

    let one = Money::from_i64(1);
    let survives = one.minus(&pd);
    let five_year_pd = one.minus(&survives.pow(5));
    let mut budget = budget();
    let years = decimal(&request.credit_period_days)?;
    let years = Rational::from_decimal(&years, &mut budget)
        .and_then(|days| days.over(&Rational::from_integer(365.into()), &mut budget))
        .map_err(|why| why.to_string())?;
    let survives = one_end(power(&decimal(&survives)?, &years, 34, &mut budget))
        .map_err(|why| format!("credit_period_days: {why}"))?;
    let lifetime_pd = one.minus(&survives);

    let total_security = borrower.collateral_value.plus(&borrower.guarantee_value);
    let recovery_rate = if borrower.total_exposure > Money::zero() {
        total_security
            .over(&borrower.total_exposure)
            .min(millionths(900_000))
    } else {
        millionths(100_000)
    };
    let lgd = one.minus(&recovery_rate);
    let secured_exposure = current_exposure
        .clone()
        .min(borrower.collateral_value.clone());
    let unsecured_exposure = current_exposure.minus(&secured_exposure).max_zero();

    let conversion_factor = match borrower.facility_type.as_str() {
        "revolving" => millionths(750_000),
        "term_loan" => one,
        _ => millionths(850_000),
    };
    let ead = current_exposure.plus(&borrower.undrawn_committed.times(&conversion_factor));

    let expected_loss = pd.times(&lgd).times(&ead);
    let unexpected_loss = expected_loss.times(&millionths(2_330_000));
    let economic_capital = unexpected_loss.minus(&expected_loss);

    let mut covenants = Vec::new();
    if grade >= 4 {
        covenants.push("Minimum interest coverage ratio: 3x".to_string());
        covenants.push("Maximum debt/equity: 2x".to_string());
    }
    if grade >= 5 {
        covenants.push("Quarterly financial reporting".to_string());
        covenants.push("Negative pledge".to_string());
        covenants.push("Cross-default provisions".to_string());
    }
    let recommendation = if grade <= 5 {
        "APPROVE"
    } else if grade >= 7 {
        "DECLINE"
    } else {
        "REVIEW"
    };

    let raroc = request.margin.as_ref().map(|margin| {
        current_exposure
            .times(margin)
            .minus(&expected_loss)
            .times(&Money::from_i64(100))
            .over(current_exposure)
    });

    Ok(CreditRiskResponse {
        borrower_id: borrower.borrower_id.clone(),
        credit_rating: rating.to_string(),
        rating_grade: grade,
        pd_calculations: json!({
            "borrower_id": borrower.borrower_id,
            "one_year_pd": pd,
            "five_year_pd": five_year_pd.to_fixed(10),
            "lifetime_pd": lifetime_pd.to_fixed(10),
            "shadow_rating": rating,
            "rating_grade": grade,
            "rating_agency_equivalent": rating,
        }),
        lgd_calculations: json!({
            "borrower_id": borrower.borrower_id,
            "facility_type": borrower.facility_type,
            "collateral_value": borrower.collateral_value.to_every_place(),
            "guarantee_value": borrower.guarantee_value.to_every_place(),
            "recovery_rate": recovery_rate.to_fixed(4),
            "loss_given_default": lgd.to_fixed(4),
            "secured_exposure": secured_exposure.to_every_place(),
            "unsecured_exposure": unsecured_exposure.to_every_place(),
        }),
        ead_calculations: json!({
            "borrower_id": borrower.borrower_id,
            "current_drawdown": current_exposure.to_every_place(),
            "undrawn_committed": borrower.undrawn_committed.to_every_place(),
            "conversion_factor": conversion_factor,
            "exposure_at_default": ead.to_fixed(2),
            "potential_future_exposure": borrower.undrawn_committed.times(&millionths(500_000)).to_fixed(2),
        }),
        expected_loss_calculations: json!({
            "borrower_id": borrower.borrower_id,
            "probability_of_default": pd,
            "loss_given_default": lgd.to_fixed(4),
            "exposure_at_default": ead.to_fixed(2),
            "expected_loss": expected_loss.to_fixed(2),
            "unexpected_loss": unexpected_loss.to_fixed(2),
            "economic_capital": economic_capital.to_fixed(2),
        }),
        total_expected_loss: expected_loss,
        risk_adjusted_return: raroc.map(|percent| percent.to_fixed(4)),
        recommendation: recommendation.to_string(),
        covenants_required: covenants,
    })
}

pub fn analyze_from_json(payload: &Value) -> Result<Value, String> {
    let request: CreditRequest = read(payload)?;
    serde_json::to_value(analyze(&request)?).map_err(|error| error.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct HistoricalPdRequest {
    pub number_defaults: i64,
    pub total_observations: i64,
    #[serde(default = "usual_confidence")]
    pub confidence_level: Money,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HistoricalPd {
    pub number_of_defaults: i64,
    pub total_observations: i64,
    pub historical_pd: String,
    pub confidence_level: Money,
    pub lower_bound: String,
    pub upper_bound: String,
    pub adjusted_pd_for_conservatism: String,
}

/// Historical PD with a binomial interval, at 90%, 95%, 99% or 99.9%.
///
/// Until 2026-12-26 any level but 95% gave the interval of 99% under its own name. Another level is refused now.
pub fn historical_pd(request: &HistoricalPdRequest) -> Result<HistoricalPd, String> {
    let (defaults, observations) = (request.number_defaults, request.total_observations);
    if defaults < 0 || defaults > observations.max(0) {
        return Err("number_defaults: it has to be from 0 to total_observations".to_string());
    }
    let levels = [
        (900_000, 1_645_000),
        (950_000, 1_960_000),
        (990_000, 2_580_000),
        (999_000, 3_291_000),
    ];
    let level = levels
        .iter()
        .find(|(level, _)| request.confidence_level == millionths(*level));
    let (_, deviations) = level.ok_or("confidence_level: send 0.90, 0.95, 0.99 or 0.999")?;
    let (pd, margin) = if observations <= 0 {
        (Money::zero(), Money::zero())
    } else {
        let observations = Money::from_i64(observations);
        let pd = Money::from_i64(defaults).over(&observations);
        let spread = pd.times(&Money::from_i64(1).minus(&pd)).over(&observations);
        let spread = spread.square_root().ok_or("number_defaults")?;
        (pd, spread.times(&millionths(*deviations)))
    };
    Ok(HistoricalPd {
        number_of_defaults: defaults,
        total_observations: observations,
        confidence_level: request.confidence_level.clone(),
        lower_bound: pd.minus(&margin).max_zero().to_fixed(6),
        upper_bound: pd.plus(&margin).min(Money::from_i64(1)).to_fixed(6),
        adjusted_pd_for_conservatism: pd.times(&millionths(1_100_000)).to_fixed(6),
        historical_pd: pd.to_fixed(6),
    })
}

pub fn historical_pd_from_json(payload: &Value) -> Result<Value, String> {
    let request: HistoricalPdRequest = read(payload)?;
    serde_json::to_value(historical_pd(&request)?).map_err(|error| error.to_string())
}
