use std::u64;

use ore_api::prelude::*;
use steel::*;

/// Sets the executor.
pub fn process_automate(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    // Parse data.
    let args = if let Ok(args) = AutomateV2::try_from_bytes(data) {
        *args
    } else if let Ok(args) = Automate::try_from_bytes(data) {
        AutomateV2 {
            amount: args.amount,
            deposit: args.deposit,
            fee: args.fee,
            mask: args.mask,
            strategy: args.strategy,
            reload: args.reload,
            conditions: AutomationConditions::default().to_bytes(),
        }
    } else {
        return Err(ProgramError::InvalidInstructionData);
    };
    let amount = u64::from_le_bytes(args.amount);
    let deposit = u64::from_le_bytes(args.deposit);
    let fee = u64::from_le_bytes(args.fee);
    let mask = u64::from_le_bytes(args.mask);
    let strategy = AutomationStrategy::from_u64(args.strategy as u64);
    let reload = u64::from_le_bytes(args.reload) > 0;
    let conditions = AutomationConditions::from_bytes(args.conditions);

    // Validate conditions.
    // If the user has specified a preference for solo or split tiles, they must use the Random strategy.
    if (conditions.solo_tiles > 0 || conditions.split_tiles > 0)
        && strategy != AutomationStrategy::Random
    {
        return Err(ProgramError::InvalidInstructionData);
    }

    // Load accounts.
    let [signer_info, automation_info, executor_info, miner_info, system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    signer_info.is_signer()?;
    automation_info.is_writable()?;
    system_program.is_program(&system_program::ID)?;

    // Do not allow permissionless execution with discretionary strategy.
    if (strategy == AutomationStrategy::Discretionary
        || strategy == AutomationStrategy::DiscretionaryBps)
        && *executor_info.key == EXECUTOR_ADDRESS
    {
        return Err(OreError::InvalidExecutor.into());
    }

    // Open miner account.
    let miner = if miner_info.data_is_empty() {
        create_program_account::<Miner>(
            miner_info,
            system_program,
            &signer_info,
            &ore_api::ID,
            &[MINER, &signer_info.key.to_bytes()],
        )?;
        let miner = miner_info.as_account_mut::<Miner>(&ore_api::ID)?;
        miner.authority = *signer_info.key;
        miner.sol = [0; 25];
        miner.sol_cumulative = [0; 25];
        miner.checkpoint_fee = 0;
        miner.checkpoint_id = 0;
        miner.sol_returned = 0;
        miner.ore_unrefined = 0;
        miner.round_id = 0;
        miner.lifetime_returned_sol = 0;
        miner.lifetime_rewards_ore = 0;
        miner.auto_return = 1;
        miner
    } else {
        miner_info
            .as_account_mut::<Miner>(&ore_api::ID)?
            .assert_mut_err(
                |m| m.authority == *signer_info.key,
                OreError::NotAuthorized.into(),
            )?
    };

    // Close account if executor is Pubkey::default().
    if *executor_info.key == Pubkey::default() {
        automation_info
            .as_account_mut::<Automation>(&ore_api::ID)?
            .assert_mut_err(
                |a| a.authority == *signer_info.key,
                OreError::NotAuthorized.into(),
            )?;
        automation_info.close(signer_info)?;
        return Ok(());
    }

    // Zero is a placeholder. Wrappers create the miner here (there is no
    // separate create-miner instruction) and then close the automation.
    // Deploy skips a stored zero before it moves lamports. A positive amount
    // below the reset-safe minimum is still rejected, because that amount
    // would be deployed.
    if automate_rejects_amount(amount) {
        return Err(OreError::AmountTooSmall.into());
    }

    // Create automation.
    let automation = if automation_info.data_is_empty() {
        create_program_account::<Automation>(
            automation_info,
            system_program,
            signer_info,
            &ore_api::ID,
            &[AUTOMATION, &signer_info.key.to_bytes()],
        )?;
        let automation = automation_info.as_account_mut::<Automation>(&ore_api::ID)?;
        automation.balance = 0;
        automation.authority = *signer_info.key;
        automation
    } else {
        automation_info
            .as_account_mut::<Automation>(&ore_api::ID)?
            .assert_mut_err(
                |a| a.authority == *signer_info.key,
                OreError::NotAuthorized.into(),
            )?
    };

    // Validate fee bps.
    if strategy == AutomationStrategy::DiscretionaryBps {
        assert!(fee <= 100, "Fee bps must be less than 1%");
    }

    // Set strategy and mask.
    automation.amount = amount;
    automation.balance += deposit;
    automation.executor = *executor_info.key;
    automation.fee = fee;
    automation.mask = mask;
    automation.strategy = strategy as u64;
    automation.reload = reload as u64;
    automation.conditions = conditions;

    // Top up checkpoint fee.
    if miner.checkpoint_fee == 0 {
        miner.checkpoint_fee = CHECKPOINT_FEE;
        miner_info.collect(CHECKPOINT_FEE, &signer_info)?;
    }

    // Transfer balance to executor.
    automation_info.collect(deposit, signer_info)?;

    Ok(())
}
