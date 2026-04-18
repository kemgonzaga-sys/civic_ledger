#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, log};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Project(Symbol), 
}

#[contracttype]
#[derive(Clone)]
pub struct Project {
    pub contractor: Address,
    pub auditor: Address,
    pub budget: i128,
    pub is_verified: bool,
}

#[contract]
pub struct CivicLedger;

#[contractimpl]
impl CivicLedger {
    pub fn create_project(env: Env, id: Symbol, contractor: Address, auditor: Address, budget: i128) {
        let project = Project {
            contractor,
            auditor,
            budget,
            is_verified: false,
        };
        env.storage().persistent().set(&DataKey::Project(id), &project);
    }

    pub fn get_project(env: Env, id: Symbol) -> Project {
        env.storage().persistent().get(&DataKey::Project(id)).expect("Project not found")
    }

    pub fn verify_milestone(env: Env, id: Symbol, auditor_addr: Address) {
        auditor_addr.require_auth();
        let key = DataKey::Project(id.clone());
        let mut project: Project = env.storage().persistent().get(&key).expect("Project not found");
        
        if auditor_addr != project.auditor {
            panic!("Unauthorized auditor");
        }

        project.is_verified = true;
        env.storage().persistent().set(&key, &project);
        env.events().publish((symbol_short!("verified"), id), project.contractor);
    }

    pub fn release_payment(env: Env, id: Symbol) {
        let key = DataKey::Project(id.clone());
        let project: Project = env.storage().persistent().get(&key).expect("Project not found");

        if !project.is_verified {
            panic!("Milestone not verified by auditor");
        }

        log!(&env, "Funds released to contractor", project.contractor, project.budget);
        env.events().publish((symbol_short!("paid"), id), project.budget);
    }
}

/* --- TESTS BLOCK --- */

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env, symbol_short};

    #[test]
    fn test_1_happy_path() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CivicLedger, ());
        let client = CivicLedgerClient::new(&env, &contract_id);

        let contractor = Address::generate(&env);
        let auditor = Address::generate(&env);
        let project_id = symbol_short!("PROJ_1");

        client.create_project(&project_id, &contractor, &auditor, &50000);
        client.verify_milestone(&project_id, &auditor);
        client.release_payment(&project_id);
    }

    #[test]
    #[should_panic(expected = "Unauthorized auditor")]
    fn test_2_unauthorized_fails() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CivicLedger, ());
        let client = CivicLedgerClient::new(&env, &contract_id);

        let contractor = Address::generate(&env);
        let real_auditor = Address::generate(&env);
        let hacker = Address::generate(&env);
        let project_id = symbol_short!("PROJ_2");

        client.create_project(&project_id, &contractor, &real_auditor, &10000);
        client.verify_milestone(&project_id, &hacker);
    }

    #[test]
    #[should_panic(expected = "Milestone not verified by auditor")]
    fn test_3_no_verification_fails() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CivicLedger, ());
        let client = CivicLedgerClient::new(&env, &contract_id);

        let project_id = symbol_short!("PROJ_3");
        client.create_project(&project_id, &Address::generate(&env), &Address::generate(&env), &25000);
        client.release_payment(&project_id);
    }

    #[test]
    fn test_4_check_budget_state() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CivicLedger, ());
        let client = CivicLedgerClient::new(&env, &contract_id);

        let project_id = symbol_short!("PROJ_4");
        client.create_project(&project_id, &Address::generate(&env), &Address::generate(&env), &75000);
        
        let project = client.get_project(&project_id);
        assert_eq!(project.budget, 75000);
    }

    #[test]
    #[should_panic(expected = "Project not found")] 
    fn test_5_ghost_project_fails() {
        let env = Env::default();
        let contract_id = env.register(CivicLedger, ());
        let client = CivicLedgerClient::new(&env, &contract_id);

        client.get_project(&symbol_short!("NONE"));
    }
}