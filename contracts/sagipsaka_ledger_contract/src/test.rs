#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, token, Address, Env};

    struct TestEnv {
        env: Env,
        contract_id: Address,
        client: SagipSakaLedgerContractClient<'static>,
        lgu: Address,
        coop: Address,
        supplier: Address,
        usdc_token: token::Client<'static>,
        usdc_admin: token::AdminClient<'static>,
    }

    fn setup_test_env() -> TestEnv {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, SagipSakaLedgerContract);
        let client = SagipSakaLedgerContractClient::new(&env, &contract_id);

        let lgu = Address::generate(&env);
        let coop = Address::generate(&env);
        let supplier = Address::generate(&env);

        let token_admin_addr = Address::generate(&env);
        let usdc_addr = env.register_stellar_asset_contract(token_admin_addr.clone());
        let usdc_token = token::Client::new(&env, &usdc_addr);
        let usdc_admin = token::AdminClient::new(&env, &usdc_addr);

        usdc_admin.mint(&lgu, &5000_0000000);

        TestEnv {
            env,
            contract_id,
            client,
            lgu,
            coop,
            supplier,
            usdc_token,
            usdc_admin,
        }
    }

    #[test]
    fn test_1_happy_path_supply_chain_lifecycle() {
        let t = setup_test_env();
        let order_id = 4001;
        let budget = 1000_0000000;

        t.client.create_order(&t.lgu, &t.coop, &t.supplier, &t.usdc_token.address, &order_id, &budget);
        assert_eq!(t.client.get_order_state(&order_id), 0);

        t.client.release_advance(&t.coop, &t.usdc_token.address, &order_id);
        assert_eq!(t.usdc_token.balance(&t.supplier), 200_0000000);
        assert_eq!(t.client.get_order_state(&order_id), 1);

        t.client.finalize_delivery(&t.lgu, &t.usdc_token.address, &order_id);
        assert_eq!(t.usdc_token.balance(&t.coop), 800_0000000);
        assert_eq!(t.client.get_order_state(&order_id), 2);
    }

    #[test]
    #[should_panic(expected = "Purchase Order ID already exists")]
    fn test_2_edge_case_duplicate_order_id() {
        let t = setup_test_env();
        t.client.create_order(&t.lgu, &t.coop, &t.supplier, &t.usdc_token.address, &55, &500_0000000);
        t.client.create_order(&t.lgu, &t.coop, &t.supplier, &t.usdc_token.address, &55, &500_0000000);
    }

    #[test]
    fn test_3_state_verification() {
        let t = setup_test_env();
        t.client.create_order(&t.lgu, &t.coop, &t.supplier, &t.usdc_token.address, &99, &200_0000000);
        assert_eq!(t.client.get_order_state(&99), 0);
    }

    #[test]
    #[should_panic(expected = "Unauthorized cooperative caller profile")]
    fn test_4_unauthorized_cooperative_caller() {
        let t = setup_test_env();
        t.client.create_order(&t.lgu, &t.coop, &t.supplier, &t.usdc_token.address, &101, &1000_0000000);
        
        let malicious_coop = Address::generate(&t.env);
        t.client.release_advance(&malicious_coop, &t.usdc_token.address, &101);
    }

    #[test]
    #[should_panic(expected = "Order advance must be processed before final delivery settlement")]
    fn test_5_finalize_without_advance_trigger() {
        let t = setup_test_env();
        t.client.create_order(&t.lgu, &t.coop, &t.supplier, &t.usdc_token.address, &202, &1000_0000000);
        t.client.finalize_delivery(&t.lgu, &t.usdc_token.address, &202);
    }
}