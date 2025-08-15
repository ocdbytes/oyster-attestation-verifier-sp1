use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, msg, program_error::ProgramError,
    pubkey::Pubkey,
};
use sp1_solana::verify_proof;

#[cfg(not(feature = "no-entrypoint"))]
solana_program::entrypoint!(process_instruction);

const OYSTER_PROGRAM_VKEY_HASH: &str = "";

#[derive(BorshDeserialize, BorshSerialize)]
pub struct SP1Groth16Proof {
    pub proof: Vec<u8>,
    pub sp1_public_inputs: Vec<u8>,
}

pub fn process_instruction(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    // Deserialize the SP1Groth16Proof from the instruction data.
    let groth16_proof = SP1Groth16Proof::try_from_slice(instruction_data)
        .map_err(|_| ProgramError::InvalidInstructionData)?;

    // Get the SP1 Groth16 verification key from the `sp1-solana` crate.
    let vk = sp1_solana::GROTH16_VK_5_0_0_BYTES;

    // Verify the proof.
    verify_proof(
        &groth16_proof.proof,
        &groth16_proof.sp1_public_inputs,
        OYSTER_PROGRAM_VKEY_HASH,
        vk,
    )
    .map_err(|_| ProgramError::InvalidInstructionData)?;

    // Print out the public values.
    let mut reader = groth16_proof.sp1_public_inputs.as_slice();
    let timestamp: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    let pcr_0: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    let pcr_1: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    let pcr_2: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    let pub_key: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    let pub_key_attestation: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    let user_data_size: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    let user_data: Vec<u8> = BorshDeserialize::deserialize(&mut reader).unwrap();
    msg!("Public values: (timestamp: {:?}, PCR0: {:?}, PCR1: {:?}, PCR2: {:?}, pub_key: {:?}, pub_key_attestation: {:?}, user_data_size: {:?}, user_data: {:?})", timestamp, pcr_0, pcr_1, pcr_2, pub_key, pub_key_attestation, user_data_size, user_data);

    Ok(())
}
