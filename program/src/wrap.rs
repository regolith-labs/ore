use ore_api::prelude::*;
use solana_program::{
    log::sol_log,
    native_token::{lamports_to_sol, LAMPORTS_PER_SOL},
    pubkey,
    rent::Rent,
};
use steel::*;

/// Receivables PDA of the ore-liq program. The whole sweep lands here.
const RECEIVABLES: Pubkey = pubkey!("Ag3AkRaEbqu3yEVibhEQsgEAxoLrC2MyEcxSEXRxfCuu");

/// Send vaulted SOL from the treasury to the reserve.
pub fn process_wrap(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let args = Wrap::try_from_bytes(data)?;
    let amount = u64::from_le_bytes(args.amount);

    let [signer_info, board_info, receivables_info, treasury_info, ore_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    signer_info.is_signer()?.has_address(&BURY_AUTHORITY)?;
    board_info.has_address(&BOARD_ADDRESS)?;
    receivables_info.is_writable()?.has_address(&RECEIVABLES)?;
    treasury_info.as_account_mut::<Treasury>(&ore_api::ID)?;
    ore_program.is_program(&ore_api::ID)?;

    let balance = treasury_info.lamports() - Rent::get()?.minimum_balance(Treasury::SIZE);
    let amount = (LAMPORTS_PER_SOL * 100).min(balance).min(amount);
    if amount > 0 {
        treasury_info.send(amount, receivables_info);
        sol_log(&format!("Sent {} SOL to the reserve", lamports_to_sol(amount)).as_str());
    }

    let min_balance = Rent::get()?.minimum_balance(Treasury::SIZE);
    assert!(
        treasury_info.lamports() >= min_balance,
        "Insufficient SOL balance"
    );

    let ts = Clock::get()?.unix_timestamp;
    program_log(
        &[board_info.clone(), ore_program.clone()],
        LiqEvent {
            disc: 3,
            sol_amount: amount,
            recipient: *receivables_info.key,
            ts,
        }
        .to_bytes(),
    )?;

    Ok(())
}
