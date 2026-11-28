use ore_mint_api::consts::MAX_SUPPLY;

use crate::consts::ONE_ORE;

/// Returns `(main, motherlode, total)` mint amounts for a round given circulating supply.
///
/// Schedule (per round):
/// - Below 600k: main = 1.00, motherlode = 0.20
/// - At 600k, then every additional 100k: main −0.05, motherlode −0.01
/// - Floor at 2.4M+: main = 0.05, motherlode = 0.01
///
/// Amounts are clamped so `total <= remaining` supply under `MAX_SUPPLY`.
pub fn emission_amounts(circulating: u64) -> (u64, u64, u64) {
    let remaining = MAX_SUPPLY.saturating_sub(circulating);
    if remaining == 0 {
        return (0, 0, 0);
    }

    // Amounts are hundredths of one ORE.
    let (main, motherlode) = match circulating {
        x if x < 600_000 * ONE_ORE => (100, 20),
        x if x < 700_000 * ONE_ORE => (95, 19),
        x if x < 800_000 * ONE_ORE => (90, 18),
        x if x < 900_000 * ONE_ORE => (85, 17),
        x if x < 1_000_000 * ONE_ORE => (80, 16),
        x if x < 1_100_000 * ONE_ORE => (75, 15),
        x if x < 1_200_000 * ONE_ORE => (70, 14),
        x if x < 1_300_000 * ONE_ORE => (65, 13),
        x if x < 1_400_000 * ONE_ORE => (60, 12),
        x if x < 1_500_000 * ONE_ORE => (55, 11),
        x if x < 1_600_000 * ONE_ORE => (50, 10),
        x if x < 1_700_000 * ONE_ORE => (45, 9),
        x if x < 1_800_000 * ONE_ORE => (40, 8),
        x if x < 1_900_000 * ONE_ORE => (35, 7),
        x if x < 2_000_000 * ONE_ORE => (30, 6),
        x if x < 2_100_000 * ONE_ORE => (25, 5),
        x if x < 2_200_000 * ONE_ORE => (20, 4),
        x if x < 2_300_000 * ONE_ORE => (15, 3),
        x if x < 2_400_000 * ONE_ORE => (10, 2),
        _ => (5, 1),
    };
    let mut main = main * ONE_ORE / 100;
    let mut motherlode = motherlode * ONE_ORE / 100;

    let mut total = main + motherlode;
    if total > remaining {
        // Prefer preserving main when trimming against remaining supply.
        main = main.min(remaining);
        motherlode = remaining.saturating_sub(main);
        total = remaining;
    }

    (main, motherlode, total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use spl_token::amount_to_ui_amount;

    fn ore(amount: f64) -> u64 {
        (amount * ONE_ORE as f64).round() as u64
    }

    #[test]
    fn below_cut_start_is_base_rate() {
        assert_eq!(emission_amounts(0), (ore(1.0), ore(0.2), ore(1.2)));
        assert_eq!(
            emission_amounts(600_000 * ONE_ORE - 1),
            (ore(1.0), ore(0.2), ore(1.2))
        );
    }

    #[test]
    fn at_max_supply_is_zero() {
        assert_eq!(emission_amounts(MAX_SUPPLY), (0, 0, 0));
        assert_eq!(emission_amounts(MAX_SUPPLY + 1), (0, 0, 0));
    }

    #[test]
    fn never_exceeds_remaining() {
        let remaining = 1_000;
        let circulating = MAX_SUPPLY - remaining;
        let (main, motherlode, total) = emission_amounts(circulating);
        assert!(total <= remaining);
        assert_eq!(main + motherlode, total);
    }

    #[test]
    fn matches_schedule_table() {
        // (circulating lower bound in ORE, main, motherlode)
        let cases = [
            (0.0, 1.00, 0.20),
            (599_999.0, 1.00, 0.20),
            (600_000.0, 0.95, 0.19),
            (700_000.0, 0.90, 0.18),
            (800_000.0, 0.85, 0.17),
            (900_000.0, 0.80, 0.16),
            (1_000_000.0, 0.75, 0.15),
            (1_100_000.0, 0.70, 0.14),
            (1_200_000.0, 0.65, 0.13),
            (1_300_000.0, 0.60, 0.12),
            (1_400_000.0, 0.55, 0.11),
            (1_500_000.0, 0.50, 0.10),
            (1_600_000.0, 0.45, 0.09),
            (1_700_000.0, 0.40, 0.08),
            (1_800_000.0, 0.35, 0.07),
            (1_900_000.0, 0.30, 0.06),
            (2_000_000.0, 0.25, 0.05),
            (2_100_000.0, 0.20, 0.04),
            (2_200_000.0, 0.15, 0.03),
            (2_300_000.0, 0.10, 0.02),
            (2_400_000.0, 0.05, 0.01),
            (2_900_000.0, 0.05, 0.01),
        ];

        for (circulating_ore, expected_main, expected_ml) in cases {
            let circulating = ore(circulating_ore);
            let (main, motherlode, total) = emission_amounts(circulating);
            assert_eq!(
                main,
                ore(expected_main),
                "circulating={circulating_ore}: main {} ORE, expected {expected_main}",
                amount_to_ui_amount(main, 11),
            );
            assert_eq!(
                motherlode,
                ore(expected_ml),
                "circulating={circulating_ore}: motherlode {} ORE, expected {expected_ml}",
                amount_to_ui_amount(motherlode, 11),
            );
            assert_eq!(main + motherlode, total);
        }
    }

    #[test]
    fn range_upper_bounds_stay_in_prior_bucket() {
        // Just below the next cut should still use the previous step.
        assert_eq!(
            emission_amounts(ore(700_000.0) - 1),
            (ore(0.95), ore(0.19), ore(1.14))
        );
        assert_eq!(
            emission_amounts(ore(2_400_000.0) - 1),
            (ore(0.10), ore(0.02), ore(0.12))
        );
    }
}
