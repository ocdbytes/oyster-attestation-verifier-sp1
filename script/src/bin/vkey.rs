use sp1_sdk::{include_elf, HashableKey, ProverClient};

pub const OYSTER_ELF: &[u8] = include_elf!("oyster-program");

fn main() {
    let prover = ProverClient::from_env();
    let (_, vk) = prover.setup(OYSTER_ELF);
    println!("{}", vk.bytes32());
}
