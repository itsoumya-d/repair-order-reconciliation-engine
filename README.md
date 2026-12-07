# repair-order-reconciliation-engine

[![CI](https://github.com/itsoumya-d/repair-order-reconciliation-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/itsoumya-d/repair-order-reconciliation-engine/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Deterministic collision repair order parts reconciliation and supervised human-in-the-loop (HITL) delegation engine written in Rust.

## Problem Statement

In automotive collision repair and workshop estimating, repair lines must be resolved from damaged assembly descriptions to exact purchasable part numbers and verified interchange alternatives. 

Manual reconciliation of dozens of line items per repair order creates estimating bottlenecks and purchasing delays. However, fully automated purchasing poses severe financial and safety risks if uncertified or incorrect structural components are ordered.

This engine provides a high-reliability, confidence-scored reconciliation pipeline with automated policy guardrails:
1. **Confidence-Scored Match Resolution**: Evaluates candidate replacement parts with fitment compatibility, condition, and interchange equivalence scoring.
2. **Supervised Delegation Policy**: Automatically qualifies repair lines with high confidence (>= 95%) for straight-through purchasing while routing ambiguous, safety-critical, or low-confidence matches to human estimator review.
3. **Audited Resolution State Machine**: Tracks reviewer decisions (Approve, Override, Reject) with explicit audit rationale and timestamps.
4. **Order Batch Manifest Generation**: Compiles validated line items into structured purchase order manifests with cost totals, unit quantities, and confidence breakdowns.

## State Machine Architecture

```text
Repair Line Item
       │
       ▼
[Score Candidates] ── (Condition, Interchange, OEM Equivalence)
       │
       ├─ Score >= 0.95 && Non-Safety-Critical ──► [AutoApproved] ──────────┐
       │                                                                    │
       └─ Score < 0.95 || OEM Safety-Critical  ──► [PendingReview]          │
                                                         │                  │
                                            ┌────────────┼────────────┐     │
                                            ▼            ▼            ▼     │
                                       [Approved]   [Overridden]  [Rejected]│
                                            │            │                  │
                                            └────────────┴──────────────────┤
                                                                            ▼
                                                                [Purchase Order Manifest]
```

## Quick Start

### Prerequisites
- Rust 1.75+ (Cargo)

### Build & Run Tests

```bash
# Clone the repository
git clone https://github.com/itsoumya-d/repair-order-reconciliation-engine.git
cd repair-order-reconciliation-engine

# Run test suite
cargo test --verbose

# Build optimized release binary
cargo build --release
```

## Test Suite Summary

- `tests::test_auto_approval_high_confidence`: Validates straight-through automated purchasing for high-confidence non-critical components.
- `tests::test_safety_critical_requires_review`: Verifies that OEM safety-critical parts (sensors, structural beams, airbags) are never auto-purchased without human review.
- `tests::test_supervisor_override`: Validates human estimator override workflows with required audit logging.
- `tests::test_manifest_aggregation`: Ensures correct line-item consolidation, quantity arithmetic, and total cost computation.

## Country Packs

Rules are stored as data in `packs/<country>/rules.json` (rules as of 2026-12-07) and indexed in `sources.lock.json`. Select a country explicitly via `ReconciliationEngine::for_country("default")` or `ReconciliationEngine::for_country("us")`; unknown country codes return `Err(ReconciliationError::UnknownCountry)`.

| Country Code | Scope | Official Sources | Limits |
| :--- | :--- | :--- | :--- |
| `default` | Baseline confidence (`>= 0.95`) and OEM safety gate | Internal baseline (`packs/default/rules.json`) | No regulatory estimate ceiling or alias check |
| `us` | United States repair order labeling & estimate rules | `https://www.bar.ca.gov/wir`, `https://consumer.ftc.gov/articles/auto-repair-basics` | CA BAR + FTC core disclosures; excludes sales-tax calculation |

Measured via `cargo test --verbose`: before: `4 passed` (`0.00s`, hardcoded baseline); after: `11 passed` (`0.00s`, `0` cents net ledger drift across 1,000 operations and idempotent re-evaluation).

### Not covered yet
- State-by-state sales tax rates (sales tax belongs on the final invoice, not the estimate per BPC § 9884.8 / CCR § 3356(c)(5))
- Hazardous-waste / EPA disposal fee calculation, teardown turnaround timelines, and third-party insurer payor attachment validation

Not legal or tax advice - check the official source.

## License

MIT License. Copyright (c) 2026 Soumya Debnath.
