use litesvm::LiteSVM;
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    message::Message,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    system_program,
    transaction::Transaction,
};

#[test]
fn test_initialize() {
    let mut svm = LiteSVM::new();
    let payer = Keypair::new();
    
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    
    let program_id = Pubkey::new_unique();
    let program_bytes = include_bytes!("../target/deploy/solana_borg.so");
    svm.deploy_program(program_id, program_bytes);
    
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[0],
        vec![],
    );
    
    let recent_blockhash = svm.latest_blockhash();
    let message = Message::new(&[instruction], Some(&payer.pubkey()));
    let transaction = Transaction::new(&[&payer], message, recent_blockhash);
    
    let result = svm.send_transaction(transaction);
    assert!(result.is_ok());
}

#[test]
fn test_process() {
    let mut svm = LiteSVM::new();
    let payer = Keypair::new();
    
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    
    let program_id = Pubkey::new_unique();
    let program_bytes = include_bytes!("../target/deploy/solana_borg.so");
    svm.deploy_program(program_id, program_bytes);
    
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[1],
        vec![],
    );
    
    let recent_blockhash = svm.latest_blockhash();
    let message = Message::new(&[instruction], Some(&payer.pubkey()));
    let transaction = Transaction::new(&[&payer], message, recent_blockhash);
    
    let result = svm.send_transaction(transaction);
    assert!(result.is_ok());
}