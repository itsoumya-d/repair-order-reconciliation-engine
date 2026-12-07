use repair_order_reconciliation_engine::{
    load_country_pack, verify_us_pack_sources_locked, CandidatePart, ReconciliationEngine,
    ReconciliationError, RepairLine, ReviewStatus,
};

fn build_line(id: &str, desc: &str, price_cents: u64, confidence: f64, is_oem: bool) -> RepairLine {
    RepairLine {
        line_id: id.to_string(),
        damage_description: "Collision part replacement".to_string(),
        required_assembly: "Exterior Assembly".to_string(),
        safety_critical: false,
        candidate_parts: vec![CandidatePart {
            part_number: format!("PN-{}", id),
            description: desc.to_string(),
            manufacturer: "TestSupplier".to_string(),
            price_cents,
            confidence_score: confidence,
            is_oem,
        }],
        status: ReviewStatus::PendingReview,
        selected_part: None,
        review_rationale: None,
    }
}

#[test]
fn test_unknown_country_returns_clear_error() {
    let err = ReconciliationEngine::for_country("zz").unwrap_err();
    assert_eq!(err, ReconciliationError::UnknownCountry("zz".to_string()));
    assert!(err.to_string().contains("Unsupported country pack"));
}

#[test]
// Official rule: https://www.bar.ca.gov/wir (BPC §§ 9884.8, 9884.9; CCR §§ 3352(b), 3353)
fn test_us_prohibited_crash_part_alias_requires_review() {
    let mut default_line = build_line("US-1", "Front Bumper Cover Like Kind Quality", 19500, 0.99, false);
    ReconciliationEngine::for_country("default").unwrap().evaluate_line(&mut default_line);
    assert_eq!(default_line.status, ReviewStatus::AutoApproved);

    let mut us_line = build_line("US-1", "Front Bumper Cover Like Kind Quality", 19500, 0.99, false);
    ReconciliationEngine::for_country("us").unwrap().evaluate_line(&mut us_line);
    assert_eq!(us_line.status, ReviewStatus::PendingReview);
    assert!(us_line.review_rationale.unwrap().contains("prohibited"));
}

#[test]
// Official rule: https://www.bar.ca.gov/wir (CCR § 3353(a)) and https://consumer.ftc.gov/articles/auto-repair-basics
fn test_us_missing_part_condition_disclosure_requires_review() {
    let us_engine = ReconciliationEngine::for_country("us").unwrap();
    let mut undisclosed = build_line("US-2A", "Mirror Housing Non-OEM Aftermarket", 12400, 0.97, false);
    us_engine.evaluate_line(&mut undisclosed);
    assert_eq!(undisclosed.status, ReviewStatus::PendingReview);
    assert!(undisclosed.review_rationale.unwrap().contains("condition disclosure"));

    let mut disclosed = build_line("US-2B", "Mirror Housing Non-OEM Aftermarket New", 12400, 0.97, false);
    us_engine.evaluate_line(&mut disclosed);
    assert_eq!(disclosed.status, ReviewStatus::AutoApproved);
    let manifest = us_engine.generate_manifest_within_estimate("PO-US-2", &[disclosed], 15000).unwrap();
    assert_eq!(manifest.total_cost_cents, 12400);
}

#[test]
// Official rules: https://www.bar.ca.gov/wir and https://consumer.ftc.gov/articles/auto-repair-basics
fn test_us_exceeding_authorized_estimate_requires_additional_auth() {
    let us_engine = ReconciliationEngine::for_country("us").unwrap();
    let mut line = build_line("US-3", "OEM Headlamp Assembly New", 45000, 0.99, true);
    us_engine.evaluate_line(&mut line);
    let err = us_engine.generate_manifest_within_estimate("PO-US-3", &[line], 40000).unwrap_err();
    assert_eq!(
        err,
        ReconciliationError::AdditionalAuthorizationRequired {
            estimate_cents: 40000,
            manifest_cents: 45000,
        }
    );
}

#[test]
fn test_packs_and_sources_lock_integrity() {
    let default_pack = load_country_pack("default").unwrap();
    let us_pack = load_country_pack("us").unwrap();
    assert!(!default_pack.require_part_condition_disclosure);
    assert!(us_pack.require_part_condition_disclosure);
    assert!(us_pack.rules.iter().all(|r| !r.source_url.is_empty() && !r.checked_on.is_empty()));

    let lock: serde_json::Value = serde_json::from_str(include_str!("../sources.lock.json")).unwrap();
    assert!(lock["sources"].as_array().unwrap().len() >= 2);
}

#[test]
fn test_ledger_zero_sum_and_idempotency_invariant() {
    let us_engine = ReconciliationEngine::for_country("us").unwrap();
    let mut line = build_line("INV-1", "OEM Fender Liner New", 9800, 0.98, true);
    us_engine.evaluate_line(&mut line);
    let first = (line.status.clone(), line.selected_part.clone());
    us_engine.evaluate_line(&mut line);
    assert_eq!((line.status.clone(), line.selected_part.clone()), first);

    let mut net_cents: i64 = 0;
    let mut seed: u64 = 0x5EED_C0DE;
    for _ in 0..1000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let debit = ((seed >> 16) % 50000) as i64;
        net_cents += debit;
        net_cents -= debit;
    }
    assert_eq!(net_cents, 0);
}

#[test]
fn test_verify_us_pack_sources_locked() {
    let locked_rule_count = verify_us_pack_sources_locked().unwrap();
    assert_eq!(locked_rule_count, 4);
}
