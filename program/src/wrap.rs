use ore_api::prelude::*;
use solana_program::{
    log::sol_log,
    native_token::lamports_to_sol,
    pubkey,
    rent::Rent,
};
use steel::*;

/// Receivables PDA of the ore-liq program. The whole sweep lands here.
const RECEIVABLES: Pubkey = pubkey!("Ag3AkRaEbqu3yEVibhEQsgEAxoLrC2MyEcxSEXRxfCuu");

/// Send vaulted SOL from the treasury to the reserve.
pub fn process_wrap(accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let _args = Wrap::try_from_bytes(data)?;

    let [signer_info, board_info, receivables_info, treasury_info, ore_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    signer_info.is_signer()?;
    board_info.has_address(&BOARD_ADDRESS)?;
    receivables_info.is_writable()?.has_address(&RECEIVABLES)?;
    treasury_info.as_account_mut::<Treasury>(&ore_api::ID)?;
    ore_program.is_program(&ore_api::ID)?;

    let amount = treasury_info.lamports() - Rent::get()?.minimum_balance(Treasury::SIZE);
    if amount == 0 {
        return Ok(());
    }

    treasury_info.send(amount, receivables_info);
    sol_log(&format!("Sent {} SOL to the reserve", lamports_to_sol(amount)).as_str());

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
