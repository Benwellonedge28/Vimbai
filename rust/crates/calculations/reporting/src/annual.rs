//! An annual report: which parts of it are finished, which filings were made, and by when it all has to be done.
//!
//! One part that is not finished holds the report, also when it is not required. The opinion of the auditor does not hold it: any
//! other than `unqualified` is written beside the status.

use serde::Deserialize;
use serde_json::{json, Value};
use vimbai_common::dates::{date_after, day_of};

use crate::read;

fn yes() -> bool {
    true
}

fn pending() -> String {
    "pending".to_string()
}

#[derive(Debug, Clone, Deserialize)]
struct Section {
    #[serde(default)]
    name: String,
    #[serde(default = "yes")]
    required: bool,
    #[serde(default = "pending")]
    status: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    #[serde(default)]
    company_id: String,
    fiscal_year: String,
    /// The last day of the year of the company. Without it, 31 December of `fiscal_year`.
    #[serde(default)]
    year_end: Option<String>,
    #[serde(default)]
    sections_included: Vec<Section>,
    #[serde(default)]
    audit_opinion: String,
    #[serde(default)]
    regulatory_filings: Vec<String>,
}

/// The last day of the month that is so many months after a date.
fn month_end_after(date: &str, months: u32) -> Option<String> {
    day_of(date)?;
    let year: u32 = date.get(..4)?.parse().ok()?;
    let month: u32 = date.get(5..7)?.parse().ok()?;
    // the first day of the month after that one, less a day
    let first = year * 12 + month + months;
    date_after(&format!("{:04}-{:02}-01", first / 12, first % 12 + 1), -1)
}

/// How far the report is.
///
/// The deadlines are three months after the end of the year for the stock market, four for the report and six for the meeting of
/// the shareholders. Until 2026-12-26 they were in the year the report is about, before that year had ended, and a report
/// without any parts was ready.
pub fn report_from_json(payload: &Value) -> Result<Value, String> {
    let request: Request = read(payload)?;
    let sections = &request.sections_included;
    let is_done = |section: &Section| section.status == "completed";
    let completed = sections.iter().filter(|section| is_done(section)).count();
    let waiting = sections.len() - completed;
    let mut outstanding: Vec<&str> = sections
        .iter()
        .filter(|section| section.required && !is_done(section))
        .map(|section| section.name.as_str())
        .collect();
    let ready = waiting == 0 && !sections.is_empty();
    if sections.is_empty() {
        outstanding.push("No sections were sent");
    } else if outstanding.is_empty() {
        outstanding.push("All required sections completed");
    }
    let mut status = if ready {
        "Ready for publication"
    } else {
        "In preparation"
    }
    .to_string();
    let opinion = request.audit_opinion.as_str();
    if !["", "unqualified"].contains(&opinion) {
        status.push_str(&format!(" ({opinion} opinion)"));
    }
    let year_end = request
        .year_end
        .unwrap_or_else(|| format!("{}-12-31", request.fiscal_year));
    let after = |months: u32| {
        month_end_after(&year_end, months).ok_or_else(|| {
            format!("{year_end} is not a date: send fiscal_year as 2026, or year_end")
        })
    };
    let filed = |name: &str| {
        request
            .regulatory_filings
            .iter()
            .any(|filing| filing == name)
    };
    let lines: Vec<Value> = sections
        .iter()
        .map(|section| {
            json!({
                "section_name": section.name,
                "required": section.required,
                "completed": is_done(section),
                "status": section.status,
            })
        })
        .collect();
    let recommendations = if ready {
        json!(["Proceed with report publication"])
    } else {
        json!([
            "Complete all pending sections before filing deadline",
            "Obtain board approval for annual report",
            "Ensure audit opinion is attached",
            "Submit regulatory filings on time",
        ])
    };
    Ok(json!({
        "company_id": request.company_id,
        "fiscal_year": request.fiscal_year,
        "report_status": status,
        "sections": lines,
        "completed_sections": completed,
        "pending_sections": waiting,
        "regulatory_compliance": {
            "sec_filing": filed("SEC Filing"),
            "stock_exchange": filed("Stock Exchange"),
            "tax_return": filed("Tax Return"),
        },
        "filing_deadlines": {
            "sec_filing": after(3)?,
            "annual_report": after(4)?,
            "agm": after(6)?,
        },
        "outstanding_items": outstanding,
        "recommendations": recommendations,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(sections: Value) -> Value {
        json!({
            "company_id": "c1", "fiscal_year": "2026", "sections_included": sections, "audit_opinion": "unqualified",
            "regulatory_filings": ["SEC Filing", "Tax Return"],
        })
    }

    fn done() -> Value {
        json!([{ "name": "Financial Statements", "status": "completed" }])
    }

    #[test]
    fn a_part_that_is_not_finished_holds_the_report() {
        let out = report_from_json(&asked(json!([
            { "name": "Directors Report", "status": "completed" },
            { "name": "Sustainability", "required": false },
        ])))
        .unwrap();
        assert_eq!(out["report_status"], "In preparation");
        assert_eq!(
            (&out["completed_sections"], &out["pending_sections"]),
            (&json!(1), &json!(1))
        );
        // it is not required, so nothing is outstanding
        assert_eq!(
            out["outstanding_items"],
            json!(["All required sections completed"])
        );
        let out = report_from_json(&asked(json!([{ "name": "Directors Report" }]))).unwrap();
        assert_eq!(out["outstanding_items"], json!(["Directors Report"]));
    }

    #[test]
    fn the_opinion_of_the_auditor_is_written_beside_the_status() {
        let mut asked = asked(done());
        let status = |asked: &Value| report_from_json(asked).unwrap()["report_status"].clone();
        assert_eq!(status(&asked), "Ready for publication");
        asked["audit_opinion"] = json!("qualified");
        assert_eq!(status(&asked), "Ready for publication (qualified opinion)");
        asked["audit_opinion"] = json!("");
        assert_eq!(status(&asked), "Ready for publication");
    }

    #[test]
    fn filings_are_found_by_their_exact_names() {
        let out = report_from_json(&asked(done())).unwrap();
        let filings = json!({ "sec_filing": true, "stock_exchange": false, "tax_return": true });
        assert_eq!(out["regulatory_compliance"], filings);
    }

    #[test]
    fn the_deadlines_come_after_the_end_of_the_year() {
        let mut asked = asked(done());
        let dates = |asked: &Value| report_from_json(asked).unwrap()["filing_deadlines"].clone();
        let winter = json!({ "sec_filing": "2027-03-31", "annual_report": "2027-04-30", "agm": "2027-06-30" });
        assert_eq!(dates(&asked), winter);
        asked["year_end"] = json!("2026-08-31");
        let summer = json!({ "sec_filing": "2026-11-30", "annual_report": "2026-12-31", "agm": "2027-02-28" });
        assert_eq!(dates(&asked), summer);
        asked["year_end"] = json!("August");
        assert!(report_from_json(&asked).unwrap_err().contains("year_end"));
    }

    #[test]
    fn a_report_without_parts_is_not_ready() {
        let out = report_from_json(&asked(json!([]))).unwrap();
        assert_eq!(out["report_status"], "In preparation");
        assert_eq!(out["outstanding_items"], json!(["No sections were sent"]));
    }
}
