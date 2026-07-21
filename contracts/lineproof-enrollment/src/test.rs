use soroban_sdk::testutils::Events as _;
use soroban_sdk::{testutils::Address as _, Address, Env, Symbol};

use crate::{DuplicateBehavior, EnrollmentImpl, Enrollment};

fn setup() -> (Env, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let caller = Address::generate(&env);
    (env, caller)
}

#[test]
fn test_enroll_creates_record() {
    let (env, caller) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let queue_id = Symbol::new(&env, "sneaker_drop");
        let proof = EnrollmentImpl::enroll(env.clone(), caller.clone(), queue_id.clone());
        assert_eq!(proof.identity, caller);
        assert_eq!(proof.queue_id, queue_id);
        let record = EnrollmentImpl::enrollment_record(env.clone(), caller.clone(), queue_id.clone()).unwrap();
        assert_eq!(record.identity, caller);
        assert!(!record.finalized);
        assert_eq!(record.duplicate_count, 0);
    });
}

#[test]
#[should_panic(expected = "duplicate enrollment")]
fn test_enroll_rejects_duplicate_by_default() {
    let (env, caller) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let queue_id = Symbol::new(&env, "concert");
        EnrollmentImpl::enroll(env.clone(), caller.clone(), queue_id.clone());
        EnrollmentImpl::enroll(env.clone(), caller, queue_id);
    });
}

#[test]
fn test_is_enrolled_returns_correct_state() {
    let (env, caller) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let queue_id = Symbol::new(&env, "visa");
        assert!(!EnrollmentImpl::is_enrolled(env.clone(), caller.clone(), queue_id.clone()));
        EnrollmentImpl::enroll(env.clone(), caller.clone(), queue_id.clone());
        assert!(EnrollmentImpl::is_enrolled(env.clone(), caller, queue_id));
    });
}

#[test]
fn test_cancel_removes_enrollment() {
    let (env, caller) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let queue_id = Symbol::new(&env, "health");
        EnrollmentImpl::enroll(env.clone(), caller.clone(), queue_id.clone());
        EnrollmentImpl::cancel(env.clone(), caller.clone(), queue_id.clone());
        assert!(!EnrollmentImpl::is_enrolled(env.clone(), caller, queue_id));
    });
}

#[test]
#[should_panic(expected = "not enrolled")]
fn test_cancel_panics_when_not_enrolled() {
    let (env, caller) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        EnrollmentImpl::cancel(env.clone(), caller, Symbol::new(&env, "absent"));
    });
}

#[test]
fn test_multiple_users_same_queue() {
    let (env, _) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let u1 = Address::generate(&env);
        let u2 = Address::generate(&env);
        let queue_id = Symbol::new(&env, "shared");
        EnrollmentImpl::enroll(env.clone(), u1.clone(), queue_id.clone());
        EnrollmentImpl::enroll(env.clone(), u2.clone(), queue_id.clone());
        assert!(EnrollmentImpl::is_enrolled(env.clone(), u1, queue_id.clone()));
        assert!(EnrollmentImpl::is_enrolled(env.clone(), u2, queue_id));
    });
}

#[test]
fn test_set_duplicate_behavior() {
    let (env, admin) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        // Should not panic
        EnrollmentImpl::set_duplicate_behavior(env.clone(), admin, DuplicateBehavior::GrantWaitingList);
    });
}

#[test]
fn test_finalize_enrollment() {
    let (env, admin) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let user = Address::generate(&env);
        let queue_id = Symbol::new(&env, "fin_q");
        EnrollmentImpl::enroll(env.clone(), user.clone(), queue_id.clone());
        EnrollmentImpl::finalize_enrollment(env.clone(), admin.clone(), user.clone(), queue_id.clone());
        let record = EnrollmentImpl::enrollment_record(env.clone(), user, queue_id).unwrap();
        assert!(record.finalized);
    });
}

#[test]
#[should_panic(expected = "already finalized")]
fn test_finalize_twice_panics() {
    let (env, admin) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let user = Address::generate(&env);
        let queue_id = Symbol::new(&env, "fin2");
        EnrollmentImpl::enroll(env.clone(), user.clone(), queue_id.clone());
        EnrollmentImpl::finalize_enrollment(env.clone(), admin.clone(), user.clone(), queue_id.clone());
        EnrollmentImpl::finalize_enrollment(env.clone(), admin, user, queue_id);
    });
}

#[test]
fn test_enrollment_record_returns_none_when_missing() {
    let (env, caller) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let result = EnrollmentImpl::enrollment_record(env.clone(), caller, Symbol::new(&env, "missing"));
        assert!(result.is_none());
    });
}

#[test]
fn test_proof_hash_is_distinct_for_different_inputs() {
    let (env, _) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let u1 = Address::generate(&env);
        let u2 = Address::generate(&env);
        let queue_id = Symbol::new(&env, "q_hash");
        let proof1 = EnrollmentImpl::enroll(env.clone(), u1.clone(), queue_id.clone());
        let proof2 = EnrollmentImpl::enroll(env.clone(), u2.clone(), queue_id.clone());
        assert_ne!(proof1.proof_hash, proof2.proof_hash);
    });
}

#[test]
fn test_cancel_emits_identity_and_proof_hash() {
    // Issue #83: events must carry the audit payload, not just the kind.
    let (env, caller) = setup();
    let __cid = env.register(EnrollmentImpl, ());
    let __env = env.clone();
    __env.as_contract(&__cid, || {
        let queue_id = Symbol::new(&env, "health");
        let proof = EnrollmentImpl::enroll(env.clone(), caller.clone(), queue_id.clone());

        EnrollmentImpl::cancel(env.clone(), caller.clone(), queue_id.clone());

        let events = env.events().all();
        let (_contract, _topics, data) = events.last().unwrap();

        // data payload is (identity, timestamp, proof_hash)
        let (identity, _timestamp, hash): (Address, u64, soroban_sdk::BytesN<32>) =
            soroban_sdk::TryFromVal::try_from_val(&env, &data).unwrap();

        assert_eq!(identity, caller, "event must carry the enrolling identity");
        assert_eq!(hash, proof.proof_hash, "event must carry the original proof hash");
        assert_ne!(hash, soroban_sdk::BytesN::from_array(&env, &[0u8; 32]));
    });
}

