use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
};

entrypoint!(process_instruction);

#[derive(BorshSerialize, BorshDeserialize)]
struct Counter {
    authority: Pubkey, // owner who can increase/decrease
    count: u32,
}

#[derive(BorshSerialize, BorshDeserialize)]
enum InstructionData {
    Initialize, // first time setup — sets authority
    Increase,
    Decrease,
}

/**
For the main contract function need this :
 1. Program ID (public key of deployed program)
 2. All Accounts address
 3. Instruction which want to execute

 Accounts expected:
 - [0] counter_account (writable) — stores the counter data
 - [1] authority (signer) — only this wallet can increase/decrease
**/

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {

    let mut iter = accounts.iter();
    let counter_account = next_account_info(&mut iter)?;
    let authority = next_account_info(&mut iter)?;

    // Check: counter account must be owned by this program
    if counter_account.owner != program_id {
        msg!("Counter account is not owned by this program");
        return Err(ProgramError::IncorrectProgramId);
    }

    // Check: authority must have signed the transaction
    if !authority.is_signer {
        msg!("Authority did not sign the transaction");
        return Err(ProgramError::MissingRequiredSignature);
    }

    let instruction = InstructionData::try_from_slice(instruction_data)?;

    match instruction {
        // Initialize: set the authority (first time only)
        InstructionData::Initialize => {
            let counter = Counter {
                authority: *authority.key,
                count: 0,
            };
            counter.serialize(&mut *counter_account.data.borrow_mut())?;
            msg!("Counter initialized with authority: {}", authority.key);
        }

        // Increase/Decrease: only the original authority can do this
        InstructionData::Increase => {
            let mut counter = Counter::try_from_slice(&counter_account.data.borrow())?;

            // Check: signer must be the stored authority
            if counter.authority != *authority.key {
                msg!("Only the authority can increase the counter");
                return Err(ProgramError::IllegalOwner);
            }

            counter.count = counter.count.checked_add(1).ok_or(ProgramError::InvalidInstructionData)?;
            counter.serialize(&mut *counter_account.data.borrow_mut())?;
            msg!("Counter increased to: {}", counter.count);
        }

        InstructionData::Decrease => {
            let mut counter = Counter::try_from_slice(&counter_account.data.borrow())?;

            // Check: signer must be the stored authority
            if counter.authority != *authority.key {
                msg!("Only the authority can decrease the counter");
                return Err(ProgramError::IllegalOwner);
            }

            counter.count = counter.count.checked_sub(1).ok_or(ProgramError::InvalidInstructionData)?;
            counter.serialize(&mut *counter_account.data.borrow_mut())?;
            msg!("Counter decreased to: {}", counter.count);
        }
    }

    Ok(())
}