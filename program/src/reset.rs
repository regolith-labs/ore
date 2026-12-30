use entropy_api::state::Var;
use ore_api::prelude::*;
use solana_program::{keccak, log::sol_log};
use steel::*;

// TODO Integrate admin fee

/// Pays out the winners and block reward.
pub fn process_reset(accounts: &[AccountInfo<'_>], _data: &[u8]) -> ProgramResult {
    // Load accounts.
    let clock = Clock::get()?;
    let (ore_accounts, other_accounts) = accounts.split_at(14);
    sol_log(&format!("Ore accounts: {:?}", ore_accounts.len()).to_string());
    sol_log(&format!("Other accounts: {:?}", other_accounts.len()).to_string());
    let [signer_info, board_info, config_info, fee_collector_info, mint_info, round_info, round_next_info, top_miner_info, treasury_info, treasury_tokens_info, system_program, token_program, ore_program, slot_hashes_sysvar] =
        ore_accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    signer_info.is_signer()?;
    let config = config_info
        .has_address(&CONFIG_ADDRESS)?
        .as_account::<Config>(&ore_api::ID)?;
    let board = board_info
        .has_address(&BOARD_ADDRESS)?
        .as_account_mut::<Board>(&ore_api::ID)?
        .assert_mut(|b| clock.slot >= b.end_slot + config.protocol.intermission_slots)?;
    fee_collector_info
        .is_writable()?
        .has_address(&ADMIN_FEE_COLLECTOR)?;
    let round = round_info
        .as_account_mut::<Round>(&ore_api::ID)?
        .assert_mut(|r| r.id == board.round_id)?;
    round_next_info
        .is_empty()?
        .is_writable()?
        .has_seeds(&[ROUND, &(board.round_id + 1).to_le_bytes()], &ore_api::ID)?;
    let mint = mint_info.has_address(&MINT_ADDRESS)?.as_mint()?;
    let treasury = treasury_info
        .has_address(&TREASURY_ADDRESS)?
        .as_account_mut::<Treasury>(&ore_api::ID)?;
    treasury_tokens_info.as_associated_token_account(&treasury_info.key, &mint_info.key)?;
    system_program.is_program(&system_program::ID)?;
    token_program.is_program(&spl_token::ID)?;
    ore_program.is_program(&ore_api::ID)?;
    slot_hashes_sysvar.is_sysvar(&sysvar::slot_hashes::ID)?;

    // Open next round account.
    create_program_account::<Round>(
        round_next_info,
        ore_program,
        signer_info,
        &ore_api::ID,
        &[ROUND, &(board.round_id + 1).to_le_bytes()],
    )?;
    let round_next = round_next_info.as_account_mut::<Round>(&ore_api::ID)?;
    round_next.id = board.round_id + 1;
    round_next.sol = [0; 25];
    round_next.entropy = [0; 32];
    round_next.miners = [0; 25];
    round_next.closes_at = u64::MAX; // Set to max, to indicate round is waiting for first deploy to begin.
    round_next.rent_payer = *signer_info.key;
    round_next.motherlode = 0;
    round_next.winner = Pubkey::default();
    round_next.rewards = [0; 25];
    round_next.protocol_fee = 0;
    round_next.total_returned = 0;
    round_next.unique_miners = 0;

    // Sample random variable
    let (entropy_accounts, mint_accounts) = other_accounts.split_at(2);
    sol_log(&format!("Entropy accounts: {:?}", entropy_accounts.len()).to_string());
    sol_log(&format!("Mint accounts: {:?}", mint_accounts.len()).to_string());
    let [var_info, entropy_program] = entropy_accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let var = var_info
        .has_address(&VAR_ADDRESS)?
        .as_account::<Var>(&entropy_api::ID)?
        .assert(|v| v.authority == *board_info.key)?
        .assert(|v| v.slot_hash != [0; 32])?
        .assert(|v| v.seed != [0; 32])?
        .assert(|v| v.value != [0; 32])?;
    entropy_program.is_program(&entropy_api::ID)?;

    // Print the seed and slot hash.
    let seed = keccak::Hash::new_from_array(var.seed);
    let slot_hash = keccak::Hash::new_from_array(var.slot_hash);
    sol_log(&format!("var slothash: {:?}", slot_hash).to_string());
    sol_log(&format!("var seed: {:?}", seed).to_string());

    // Read the finalized value from the var.
    let value = keccak::Hash::new_from_array(var.value);
    sol_log(&format!("var value: {:?}", value).to_string());
    round.entropy = var.value;

    // Deploy stamps closes_at as end_slot + ONE_DAY_SLOTS. Reset can only land
    // at or after end_slot, and a crank outage can land after closes_at. Checkpoint
    // then treats every miner as expired and close sweeps the round. Both the
    // payout path and the no-rng refund path below still owe miners that SOL, so
    // leave a full day of slots after this reset.
    round.closes_at = extend_round_closes_at(round.closes_at, clock.slot);

    // Exit early if no slot hash was found.
    let Some(r) = round.rng() else {
        // Slot hash could not be found, refund all SOL.
        round.protocol_fee = 0;
        round.total_returned = round.total_deployed();
        round.sol = [0; 25];

        // Emit event.
        program_log(
            &[board_info.clone(), ore_program.clone()],
            ResetEvent {
                disc: 0,
                round_id: round.id,
                start_slot: board.start_slot,
                end_slot: board.end_slot,
                winning_square: u64::MAX,
                top_miner: Pubkey::default(),
                total_miners: round.unique_miners,
                motherlode: 0,
                total_deployed: round.total_deployed(),
                total_vaulted: round.protocol_fee,
                total_winnings: round.total_returned,
                total_minted: 0,
                ts: clock.unix_timestamp,
                rng: 0,
                deployed_winning_square: 0,
            }
            .to_bytes(),
        )?;

        // Update board for next round.
        board.round_id += 1;
        board.start_slot = clock.slot + 1;
        board.end_slot = u64::MAX;
        return Ok(());
    };

    // Get the winning square.
    let winning_square = round.winning_square(r);

    // Get the protocol fee.
    let (admin_fee, protocol_fee) = round.calculate_fees(winning_square);
    round.total_returned = round
        .total_deployed()
        .saturating_sub(admin_fee + protocol_fee);
    round.protocol_fee = protocol_fee;

    // Calculate mint amounts from the stepped emissions schedule.
    let (mint_amount, motherlode_mint_amount, total_mint_amount) =
        emission_amounts(mint.supply());

    // Reward main emission for the winning miner(s).
    round.rewards[0] = mint_amount;

    // With 1 in 2 odds, split the main reward.
    if round.is_split_reward(winning_square) {
        round.winner = SPLIT_ADDRESS;
    }

    // Payout the motherlode if it was activated.
    if round.did_hit_motherlode(r) {
        round.motherlode = treasury.motherlode;
        treasury.motherlode = 0;
    }

    // Mint motherlode share into the motherlode rewards pool.
    treasury.motherlode += motherlode_mint_amount;

    // Mint ORE to the treasury.
    let [mint_authority_info, mint_program] = mint_accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    mint_authority_info.as_account::<ore_mint_api::state::Authority>(&ore_mint_api::ID)?;
    mint_program.is_program(&ore_mint_api::ID)?;
    invoke_signed(
        &ore_mint_api::sdk::mint_ore(total_mint_amount),
        &[
            treasury_info.clone(),
            mint_authority_info.clone(),
            mint_info.clone(),
            treasury_tokens_info.clone(),
            token_program.clone(),
        ],
        &ore_api::ID,
        &[TREASURY],
    )?;

    // Validate top miner (dry-run - no errors on failure).
    sol_log(&format!("Winning square: {}", winning_square).to_string());
    if round.winner != SPLIT_ADDRESS && round.sol[winning_square] > 0 {
        if let Ok(miner) = top_miner_info.as_account::<Miner>(&ore_api::ID) {
            if miner.round_id == round.id {
                let top_miner_sample = round.top_miner_sample(r, winning_square);
                sol_log(&format!("Top miner sample: {}", top_miner_sample).to_string());
                sol_log(&format!("Miner cumulative: {:?}", miner.sol_cumulative).to_string());
                sol_log(&format!("Miner deployed: {:?}", miner.sol).to_string());
                if top_miner_sample >= miner.sol_cumulative[winning_square]
                    && top_miner_sample
                        < miner.sol_cumulative[winning_square] + miner.sol[winning_square]
                {
                    sol_log("Top miner verified");
                    round.winner = miner.authority;
                } else {
                    sol_log("Top miner verification failed");
                }
            } else {
                sol_log("Top miner round id mismatch");
            }
        } else {
            sol_log("Top miner account cannot be parsed");
        }
    } else {
        sol_log("Split round");
    }

    // Emit event.
    program_log(
        &[board_info.clone(), ore_program.clone()],
        ResetEvent {
            disc: 0,
            round_id: round.id,
            start_slot: board.start_slot,
            end_slot: board.end_slot,
            winning_square: winning_square as u64,
            top_miner: round.winner,
            motherlode: round.motherlode,
            total_miners: round.unique_miners,
            total_deployed: round.total_deployed(),
            total_vaulted: round.protocol_fee,
            total_winnings: round.total_returned,
            total_minted: total_mint_amount,
            ts: clock.unix_timestamp,
            rng: r,
            deployed_winning_square: round.sol[winning_square],
        }
        .to_bytes(),
    )?;

    // Update production cost EMA (lamports per whole ORE).
    // Protocol perspective: total_vaulted SOL / total ORE minted this round.
    if total_mint_amount > 0 {
        let production_cost = ((round.protocol_fee as u128) * (ONE_ORE as u128)
            / (total_mint_amount as u128)) as u64;
        const EMA_WINDOW: u128 = 20;
        board.production_cost_ema = if board.production_cost_ema == 0 {
            production_cost
        } else {
            ((production_cost as u128 + (EMA_WINDOW - 1) * board.production_cost_ema as u128)
                / EMA_WINDOW) as u64
        };
    }

    // Reset board.
    board.round_id += 1;
    board.start_slot = clock.slot + 1;
    board.end_slot = u64::MAX;

    // Do SOL transfers.
    round_info.send(admin_fee, &fee_collector_info);
    round_info.send(protocol_fee, &treasury_info);

    Ok(())
}

/// Checkpoint deadline for the round this reset is finalizing.
///
/// `max` leaves an on-time deadline alone when it is already at least
/// `ONE_DAY_SLOTS` after `reset_slot`. A later reset moves it to
/// `reset_slot + ONE_DAY_SLOTS` so miners still have a full window.
fn extend_round_closes_at(closes_at: u64, reset_slot: u64) -> u64 {
    closes_at.max(reset_slot.saturating_add(ONE_DAY_SLOTS))
}

#[cfg(test)]
mod tests {
    use super::extend_round_closes_at;
    use ore_api::consts::{ONE_DAY_SLOTS, TWELVE_HOURS_SLOTS};

    #[test]
    fn late_reset_extends_closes_at_through_a_full_day() {
        // First deploy sets closes_at = end_slot + ONE_DAY_SLOTS.
        let end_slot = 5_000_000u64;
        let original_closes_at = end_slot + ONE_DAY_SLOTS;
        // Entropy or reset crank returns after that deadline.
        let reset_slot = original_closes_at + 80_000;
        let closes_at = extend_round_closes_at(original_closes_at, reset_slot);

        assert!(closes_at >= reset_slot.saturating_add(ONE_DAY_SLOTS));
        assert_eq!(closes_at, reset_slot.saturating_add(ONE_DAY_SLOTS));

        // checkpoint.rs collects the bot fee once slot >= closes_at - 12h of
        // slots. The extended deadline keeps that window after the reset slot
        // and strictly before expiry, so the subtraction cannot underflow.
        let bot_fee_opens_at = closes_at - TWELVE_HOURS_SLOTS;
        assert!(reset_slot < bot_fee_opens_at);
        assert!(bot_fee_opens_at < closes_at);
        assert_eq!(closes_at - bot_fee_opens_at, TWELVE_HOURS_SLOTS);
    }

    #[test]
    fn on_time_reset_leaves_closes_at_unchanged() {
        // Reset in the same slot as end_slot. The original deadline is already
        // exactly ONE_DAY_SLOTS later, which is a full window after reset.
        let end_slot = 5_000_000u64;
        let original_closes_at = end_slot + ONE_DAY_SLOTS;
        let reset_slot = end_slot;
        assert!(reset_slot < original_closes_at);
        assert_eq!(
            extend_round_closes_at(original_closes_at, reset_slot),
            original_closes_at
        );
    }

    #[test]
    fn reset_near_u64_max_saturates_closes_at() {
        let closes_at = extend_round_closes_at(1, u64::MAX - 10);
        assert_eq!(closes_at, u64::MAX);
        // Same subtraction checkpoint uses for the bot-fee window.
        assert_eq!(
            closes_at - TWELVE_HOURS_SLOTS,
            u64::MAX - TWELVE_HOURS_SLOTS
        );
    }
}
