use candid::{CandidType, Deserialize};
use ic_cdk_macros::*;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Debug, CandidType, Deserialize)]
pub struct Policy {
    pub id: u64,
    pub holder: String,
    pub premium: u64,
    pub status: String,
}

#[derive(Clone, Debug, CandidType, Deserialize)]
pub struct Claim {
    pub id: u64,
    pub policy_id: u64,
    pub reason: String,
    pub status: String,
    pub claimant: String,
}

thread_local! {
    static POLICIES: RefCell<HashMap<String, Vec<Policy>>> = RefCell::new(HashMap::new());
    static CLAIMS: RefCell<HashMap<u64, Claim>> = RefCell::new(HashMap::new());
    static NEXT_POLICY_ID: RefCell<u64> = RefCell::new(1);
    static NEXT_CLAIM_ID: RefCell<u64> = RefCell::new(1);
}

#[init]
fn init() {
    // Initialize the canister
}

#[update]
fn create_policy(holder: String, premium: u64) -> u64 {
    let policy_id = NEXT_POLICY_ID.with(|id| {
        let current = *id.borrow();
        *id.borrow_mut() = current + 1;
        current
    });
    
    let caller = ic_cdk::caller().to_text();
    let policy = Policy {
        id: policy_id,
        holder,
        premium,
        status: "Active".to_string(),
    };
    
    POLICIES.with(|policies| {
        policies.borrow_mut()
            .entry(caller)
            .or_insert_with(Vec::new)
            .push(policy);
    });
    
    policy_id
}

#[query]
fn list_my_policies() -> Vec<Policy> {
    let caller = ic_cdk::caller().to_text();
    POLICIES.with(|policies| {
        policies.borrow().get(&caller).cloned().unwrap_or_default()
    })
}

#[update]
fn file_claim(policy_id: u64, reason: String) -> u64 {
    let caller = ic_cdk::caller().to_text();
    
    // Verify the caller owns the policy
    let policy_exists = POLICIES.with(|policies| {
        policies.borrow()
            .get(&caller)
            .map(|user_policies| user_policies.iter().any(|p| p.id == policy_id))
            .unwrap_or(false)
    });

    if !policy_exists {
        ic_cdk::trap("Policy not found or not owned by caller");
    }
    
    let claim_id = NEXT_CLAIM_ID.with(|id| {
        let current = *id.borrow();
        *id.borrow_mut() = current + 1;
        current
    });
    
    let claim = Claim {
        id: claim_id,
        policy_id,
        reason,
        status: "Pending".to_string(),
        claimant: caller,
    };
    
    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id, claim);
    });
    
    claim_id
}

#[query]
fn list_claims() -> Vec<Claim> {
    CLAIMS.with(|claims| {
        claims.borrow().values().cloned().collect()
    })
}

#[update]
fn review_claim(claim_id: u64, approved: bool) {
    CLAIMS.with(|claims| {
        if let Some(claim) = claims.borrow_mut().get_mut(&claim_id) {
            claim.status = if approved { "Approved".to_string() } else { "Rejected".to_string() };
        }
    });
}

#[query]
fn get_policy(policy_id: u64) -> Option<Policy> {
    let caller = ic_cdk::caller().to_text();
    POLICIES.with(|policies| {
        policies.borrow()
            .get(&caller)?
            .iter()
            .find(|p| p.id == policy_id)
            .cloned()
    })
}

#[query]
fn get_claim(claim_id: u64) -> Option<Claim> {
    CLAIMS.with(|claims| {
        claims.borrow().get(&claim_id).cloned()
    })
}
