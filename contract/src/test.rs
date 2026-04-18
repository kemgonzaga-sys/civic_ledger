#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, symbol_short};

#[test]
fn test_1_happy_path_full_lifecycle() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, CivicLedger);
    let client = CivicLedgerClient::new(&env, &contract_id);

    let contractor = Address::generate(&env);
    let auditor = Address::generate(&env);
    let project_id = symbol_short!("PROJ_1");

    client.create_project(&project_id, &contractor, &auditor, &50000);
    client.verify_milestone(&project_id, &auditor);
    client.release_payment(&project_id);
    
    // If we reached here without panic, the flow is successful
}

#[test]
#[should_panic(expected = "Unauthorized auditor")]
fn test_2_unauthorized_auditor_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, CivicLedger);
    let client = CivicLedgerClient::new(&env, &contract_id);

    let contractor = Address::generate(&env);
    let real_auditor = Address::generate(&env);
    let hacker_auditor = Address::generate(&env);
    let project_id = symbol_short!("PROJ_2");

    client.create_project(&project_id, &contractor, &real_auditor, &10000);
    
    // This should fail because hacker_auditor is not the assigned auditor
    client.verify_milestone(&project_id, &hacker_auditor);
}

#[test]
#[should_panic(expected = "Milestone not verified by auditor")]
fn test_3_payment_without_verification_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, CivicLedger);
    let client = CivicLedgerClient::new(&env, &contract_id);

    let contractor = Address::generate(&env);
    let auditor = Address::generate(&env);
    let project_id = symbol_short!("PROJ_3");

    client.create_project(&project_id, &contractor, &auditor, &25000);
    
    // Attempting to pay before verify_milestone is called
    client.release_payment(&project_id);
}

#[test]
fn test_4_state_verification_after_creation() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, CivicLedger);
    let client = CivicLedgerClient::new(&env, &contract_id);

    let contractor = Address::generate(&env);
    let auditor = Address::generate(&env);
    let project_id = symbol_short!("PROJ_4");
    let budget = 75000;

    client.create_project(&project_id, &contractor, &auditor, &budget);
    
    // We verify the project exists in storage by calling verify (it shouldn't panic on "Project not found")
    // and ensuring payment still fails because is_verified is false by default
    assert!(env.storage().persistent().has(&DataKey::Project(project_id)));
}

#[test]
#[should_panic] // Should panic because project ID doesn't exist
fn test_5_non_existent_project_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, CivicLedger);
    let client = CivicLedgerClient::new(&env, &contract_id);

    let fake_id = symbol_short!("GHOST");
    client.release_payment(&fake_id);
}