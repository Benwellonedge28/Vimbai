//! Members checked by identity, not by count: the same number of rows can still miss one member and hold another twice.

use crate::foundation::completeness::CoverageReport;
use crate::subsidiary_ledgers::reader::Member;

pub fn members(expected: &[&str], read: &[Member]) -> CoverageReport {
    let ids: Vec<&str> = read.iter().map(|member| member.id.as_str()).collect();
    CoverageReport::compare(Some(expected), &ids)
}
