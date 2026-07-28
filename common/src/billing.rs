/// PUCSL domestic tariff version bundled with this release.
pub const SRI_LANKA_TARIFF_VERSION: &str = "PUCSL-2026-05-11";

/// A completed household billing period and WattSeal's frozen PC-cost result.
#[derive(Debug, Clone, PartialEq)]
pub struct BillingPeriod {
    pub id: i64,
    pub start_timestamp_ms: i64,
    pub end_timestamp_ms: i64,
    pub household_kwh: f64,
    pub pc_kwh: f64,
    pub pc_cost_lkr: f64,
    pub tariff_version: String,
}

/// Returns the domestic energy charge, excluding the fixed monthly charge.
///
/// Block limits are prorated to the actual billing-period length, following
/// PUCSL's 30-day tariff-cycle rule.
pub fn sri_lanka_domestic_energy_charge_lkr(units: f64, billing_days: u32) -> f64 {
    let units = units.max(0.0);
    let scale = f64::from(billing_days.max(1)) / 30.0;
    let b30 = 30.0 * scale;
    let b60 = 60.0 * scale;
    let b90 = 90.0 * scale;
    let b120 = 120.0 * scale;
    let b180 = 180.0 * scale;

    if units <= b60 {
        charge_blocks(units, &[(b30, 5.0), (b60, 9.0)])
    } else if units <= b180 {
        charge_blocks(units, &[(b60, 14.0), (b90, 20.0), (b120, 28.0), (b180, 44.0)])
    } else {
        charge_blocks(units, &[(b180, 32.5), (f64::INFINITY, 100.0)])
    }
}

/// Calculates the electricity cost attributable to the recorded PC energy.
///
/// The household total is assumed to include the PC. Taking the difference
/// between the two tariff results handles block crossings automatically.
pub fn pc_incremental_cost_lkr(household_kwh: f64, pc_kwh: f64, billing_days: u32) -> f64 {
    let with_pc = household_kwh.max(0.0);
    let recorded_pc = pc_kwh.clamp(0.0, with_pc);
    let without_pc = with_pc - recorded_pc;
    (sri_lanka_domestic_energy_charge_lkr(with_pc, billing_days)
        - sri_lanka_domestic_energy_charge_lkr(without_pc, billing_days))
    .max(0.0)
}

fn charge_blocks(units: f64, blocks: &[(f64, f64)]) -> f64 {
    let mut previous_limit = 0.0;
    let mut charge = 0.0;
    for &(limit, rate) in blocks {
        let in_block = (units.min(limit) - previous_limit).max(0.0);
        charge += in_block * rate;
        if units <= limit {
            break;
        }
        previous_limit = limit;
    }
    charge
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_every_30_day_boundary() {
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(30.0, 30), 150.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(60.0, 30), 420.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(90.0, 30), 1_440.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(120.0, 30), 2_280.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(180.0, 30), 4_920.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(181.0, 30), 5_950.0);
    }

    #[test]
    fn handles_typical_low_medium_and_high_households() {
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(100.0, 30), 1_720.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(130.0, 30), 2_720.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(200.0, 30), 7_850.0);
    }

    #[test]
    fn prorates_block_limits() {
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(15.0, 15), 75.0);
        assert_eq!(sri_lanka_domestic_energy_charge_lkr(30.0, 15), 210.0);
    }

    #[test]
    fn calculates_incremental_cost_across_a_boundary() {
        let cost = pc_incremental_cost_lkr(125.0, 10.0, 30);
        let expected =
            sri_lanka_domestic_energy_charge_lkr(125.0, 30) - sri_lanka_domestic_energy_charge_lkr(115.0, 30);
        assert_eq!(cost, expected);
        assert_eq!(cost, 360.0);
    }

    #[test]
    fn caps_pc_energy_at_household_total() {
        assert_eq!(
            pc_incremental_cost_lkr(20.0, 25.0, 30),
            sri_lanka_domestic_energy_charge_lkr(20.0, 30)
        );
    }
}
