
// ─── Tests ──────────────────────────────────────────────────────────────────
#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env, String};

    fn setup() -> (Env, LandRegistryClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(LandRegistry, ());
        let client = LandRegistryClient::new(&env, &contract_id);
        client.initialize(&100u32);
        (env, client)
    }

    // 1. Happy path — claim a zone end-to-end
    #[test]
    fn test_claim_zone_happy_path() {
        let (env, client) = setup();
        let owner = Address::generate(&env);

        client.claim_zone(
            &owner,
            &5u32,
            &String::from_str(&env, "Forest"),
            &String::from_str(&env, "Timber"),
            &150u32,
        );

        let zone = client.get_zone(&5u32).unwrap();
        assert_eq!(zone.owner, owner);
        assert_eq!(zone.staked_amount, 150u32);
        assert_eq!(client.zone_count(), 1u32);
    }

    // 2. Edge case — claiming an already-claimed zone must fail
    #[test]
    #[should_panic]
    fn test_claim_zone_already_claimed() {
        let (env, client) = setup();
        let owner = Address::generate(&env);

        client.claim_zone(
            &owner,
            &1u32,
            &String::from_str(&env, "Desert"),
            &String::from_str(&env, "Minerals"),
            &100u32,
        );
        // Second claim on same zone should panic
        client.claim_zone(
            &owner,
            &1u32,
            &String::from_str(&env, "Desert"),
            &String::from_str(&env, "Minerals"),
            &100u32,
        );
    }

    // 3. State verification — zone_count increments correctly across multiple claims
    #[test]
    fn test_zone_count_increments() {
        let (env, client) = setup();
        let owner = Address::generate(&env);

        assert_eq!(client.zone_count(), 0u32);
        client.claim_zone(&owner, &10u32, &String::from_str(&env, "Wetland"), &String::from_str(&env, "Water"), &200u32);
        assert_eq!(client.zone_count(), 1u32);
        client.claim_zone(&owner, &11u32, &String::from_str(&env, "Forest"), &String::from_str(&env, "Timber"), &120u32);
        assert_eq!(client.zone_count(), 2u32);
    }

    // 4. AI price update changes market gate
    #[test]
    fn test_price_update_gates_claims() {
        let (env, client) = setup();
        let owner = Address::generate(&env);

        // AI raises price to 300
        client.update_price(&300u32);
        assert_eq!(client.get_price(), 300u32);

        // Staking 100 (below new price) must be rejected
        let result = std::panic::catch_unwind(|| {
            client.claim_zone(
                &owner,
                &20u32,
                &String::from_str(&env, "Tundra"),
                &String::from_str(&env, "Gas"),
                &100u32,
            );
        });
        assert!(result.is_err());

        // Staking at new price succeeds
        client.claim_zone(
            &owner,
            &20u32,
            &String::from_str(&env, "Tundra"),
            &String::from_str(&env, "Gas"),
            &300u32,
        );
        assert!(client.get_zone(&20u32).is_some());
    }

    // 5. Zone transfer — only owner can transfer; new owner is persisted
    #[test]
    fn test_transfer_zone_ownership() {
        let (env, client) = setup();
        let alice = Address::generate(&env);
        let bob   = Address::generate(&env);

        client.claim_zone(&alice, &7u32, &String::from_str(&env, "Savanna"), &String::from_str(&env, "Grassland"), &100u32);
        client.transfer_zone(&alice, &bob, &7u32);

        let zone = client.get_zone(&7u32).unwrap();
        assert_eq!(zone.owner, bob);
    }
}
