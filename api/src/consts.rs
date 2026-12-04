use solana_program::{pubkey, pubkey::Pubkey};

/// The authority allowed to initialize the program.
pub const ADMIN_ADDRESS: Pubkey = pubkey!("HBUh9g46wk2X89CvaNN15UmsznP59rh6od1h8JwYAopk");

/// The decimal precision of the ORE token.
/// There are 100 billion indivisible units per ORE (called "grams").
pub const TOKEN_DECIMALS: u8 = 11;

/// One ORE token, denominated in indivisible units.
pub const ONE_ORE: u64 = 10u64.pow(TOKEN_DECIMALS as u32);

/// The duration of one minute, in seconds.
pub const ONE_MINUTE: i64 = 60;

/// The duration of one hour, in seconds.
pub const ONE_HOUR: i64 = 60 * ONE_MINUTE;

/// The duration of one day, in seconds.
pub const ONE_DAY: i64 = 24 * ONE_HOUR;

/// The number of seconds for when the winning square expires.
pub const ONE_WEEK: i64 = 7 * ONE_DAY;

/// The number of slots in one week.
pub const ONE_MINUTE_SLOTS: u64 = 200;

/// The number of slots in one hour.
pub const ONE_HOUR_SLOTS: u64 = 60 * ONE_MINUTE_SLOTS;

/// The number of slots in 12 hours.
pub const TWELVE_HOURS_SLOTS: u64 = 12 * ONE_HOUR_SLOTS;

/// The number of slots in one day.
pub const ONE_DAY_SLOTS: u64 = 24 * ONE_HOUR_SLOTS;

/// The number of slots in one week.
pub const ONE_WEEK_SLOTS: u64 = 7 * ONE_DAY_SLOTS;

/// The seed of the automation account PDA.
pub const AUTOMATION: &[u8] = b"automation";

/// The seed of the board account PDA.
pub const BOARD: &[u8] = b"board";

/// The seed of the stats account PDA.
pub const STATS: &[u8] = b"stats";

/// The seed of the config account PDA.
pub const CONFIG: &[u8] = b"config";

/// The seed of the miner account PDA.
pub const MINER: &[u8] = b"miner";

/// The seed of the seeker account PDA.
pub const SEEKER: &[u8] = b"seeker";

/// The seed of the square account PDA.
pub const SQUARE: &[u8] = b"square";

/// The seed of the stake account PDA.
pub const STAKE: &[u8] = b"stake";

/// The seed of the round account PDA.
pub const ROUND: &[u8] = b"round";

/// The seed of the treasury account PDA.
pub const TREASURY: &[u8] = b"treasury";

/// The address of the mint account.
pub const MINT_ADDRESS: Pubkey = pubkey!("oreoU2P8bN6jkk3jbaiVxYnG1dCXcYxwhwyK9jSybcp");

/// The address of the sol mint account.
pub const SOL_MINT: Pubkey = pubkey!("So11111111111111111111111111111111111111112");

/// The address to indicate ORE rewards are split between all miners.
pub const SPLIT_ADDRESS: Pubkey = pubkey!("SpLiT11111111111111111111111111111111111112");

/// The address to indicate automation is permissionless.
pub const EXECUTOR_ADDRESS: Pubkey = pubkey!("executor11111111111111111111111111111111112");

/// Denominator for fee calculations.
pub const DENOMINATOR_BPS: u64 = 10_000;

/// The address of the boost reserve token account.
pub const BOOST_RESERVE_TOKEN: Pubkey = pubkey!("Gce36ZUsBDJsoLrfCBxUB5Sfq2DsGunofStvxFx6rBiD");

/// The fee paid to bots if they checkpoint a user.
pub const CHECKPOINT_FEE: u64 = 10_000; // 0.00001 SOL

/// Minimum lamports that can be deployed on one square.
///
/// Reset floors the fee for every occupied square at 1 lamport, and at another
/// lamport when that square loses. A 1-lamport square is therefore charged more
/// than it holds, and a round of those squares can never reset. Two lamports is
/// the smallest deposit the fee cannot exceed.
///
/// Zero is not a deploy. `automate` may store it so a wrapper can create the
/// miner account, and `deploy` skips that automation before moving lamports.
pub const MIN_DEPLOY_LAMPORTS: u64 = 2;

/// `automate` rejects positive amounts that deploy can never land. Zero is a
/// placeholder, not dust: it creates or updates the miner and is skipped on crank.
pub fn automate_rejects_amount(amount: u64) -> bool {
    amount > 0 && amount < MIN_DEPLOY_LAMPORTS
}

/// True when this per-square amount must not be written onto a selected square.
///
/// Zero and every amount below [`MIN_DEPLOY_LAMPORTS`] are included. An empty
/// mask selects nothing, so there is no square to under-fund.
pub fn deploy_rejects_amount(amount: u64, any_square_selected: bool) -> bool {
    any_square_selected && amount < MIN_DEPLOY_LAMPORTS
}

/// Stored automation amount that must not be cranked.
///
/// `deploy` returns before it starts a round, tops up the checkpoint fee, or
/// pays the executor. Those steps run for a normal deploy; a placeholder has
/// nothing to deploy and must not trigger them.
pub fn automation_amount_is_placeholder(amount: u64) -> bool {
    amount == 0
}

/// Amount paid to bots per transaction for auto-compounding staking yield, in lamports.
pub const COMPOUND_FEE_PER_TRANSACTION: u64 = 7_000;

/// The fee paid to the admin for each transaction.
pub const ADMIN_FEE: u64 = 100; // 1%

/// The address to receive the admin fee.
pub const ADMIN_FEE_COLLECTOR: Pubkey = pubkey!("DyB4Kv6V613gp2LWQTq1dwDYHGKuUEoDHnCouGUtxFiX");

/// The swap program used for buybacks.
pub const SWAP_PROGRAM: Pubkey = pubkey!("JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4");

/// The address of the var account.
pub const VAR_ADDRESS: Pubkey = pubkey!("BWCaDY96Xe4WkFq1M7UiCCRcChsJ3p51L5KrGzhxgm2E");

/// The address which can call the bury and wrap instructions.
pub const BURY_AUTHORITY: Pubkey = pubkey!("HNWhK5f8RMWBqcA7mXJPaxdTPGrha3rrqUrri7HSKb3T");

/// The address of the board account.
pub const BOARD_ADDRESS: Pubkey = pubkey!("BrcSxdp1nXFzou1YyDnQJcPNBNHgoypZmTsyKBSLLXzi");

/// The address of the treasury account.
pub const TREASURY_ADDRESS: Pubkey = pubkey!("45db2FSR4mcXdSVVZbKbwojU6uYDpMyhpEi7cC8nHaWG");

/// The address of the config account.
pub const CONFIG_ADDRESS: Pubkey = pubkey!("9c9X7aDRAF41faiDs94ELjT19UrGnn72wBW9hPsS4Awy");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automate_allows_zero_and_rejects_dust() {
        assert!(!automate_rejects_amount(0));
        assert!(automation_amount_is_placeholder(0));

        assert!(automate_rejects_amount(1));
        assert!(!automation_amount_is_placeholder(1));

        assert!(!automate_rejects_amount(MIN_DEPLOY_LAMPORTS));
        assert!(!automation_amount_is_placeholder(MIN_DEPLOY_LAMPORTS));
        assert!(!automate_rejects_amount(u64::MAX));
    }

    #[test]
    fn deploy_rejects_zero_and_dust_on_a_selected_square() {
        for amount in [0u64, 1] {
            assert!(deploy_rejects_amount(amount, true));
            assert!(
                !deploy_rejects_amount(amount, false),
                "an empty mask does not fund a square"
            );
        }
        assert!(!deploy_rejects_amount(MIN_DEPLOY_LAMPORTS, true));
        assert!(!deploy_rejects_amount(MIN_DEPLOY_LAMPORTS, false));
        assert!(!deploy_rejects_amount(50, true));
    }
}
