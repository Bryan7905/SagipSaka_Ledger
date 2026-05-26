#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    OrderAmount(u32),     // Maps unique Purchase Order ID to its total USDC value
    OrderCoop(u32),       // Maps Order ID to the designated Cooperative address
    OrderSupplier(u32),   // Maps Order ID to the whitelisted logistics/fuel supplier
    OrderState(u32),      // 0 = Locked, 1 = AdvanceReleased, 2 = FullySettled
    IsInit,
}

#[contract]
pub struct SagipSakaLedgerContract;

#[contractimpl]
impl SagipSakaLedgerContract {
    /// Step 1: LGU creates a Purchase Order, locking the entire procurement budget in the contract escrow
    pub fn create_order(env: Env, lgu: Address, coop: Address, supplier: Address, token_addr: Address, order_id: u32, total_amount: i128) {
        lgu.require_auth();
        if total_amount <= 0 {
            panic!("Order budget allocation must be positive");
        }

        let state_key = DataKey::OrderState(order_id);
        if env.storage().instance().has(&state_key) {
            panic!("Purchase Order ID already exists");
        }

        let token_client = token::Client::new(&env, &token_addr);
        // Transfer the full LGU crop procurement fund allocation into contract custody hold
        token_client.transfer(&lgu, &env.current_contract_address(), &total_amount);

        env.storage().instance().set(&state_key, &0_u32); // State: Locked
        env.storage().instance().set(&DataKey::OrderAmount(order_id), &total_amount);
        env.storage().instance().set(&DataKey::OrderCoop(order_id), &coop);
        env.storage().instance().set(&DataKey::OrderSupplier(order_id), &supplier);
    }

    /// Step 2: Cooperative requests an automated 20% advance payment to fund fuel and logistics suppliers
    pub fn release_advance(env: Env, coop: Address, token_addr: Address, order_id: u32) {
        coop.require_auth();

        let state_key = DataKey::OrderState(order_id);
        let current_state: u32 = env.storage().instance().get(&state_key).unwrap_or(3);
        if current_state != 0 {
            panic!("Order is not in a valid state to release logistics advances");
        }

        let assigned_coop: Address = env.storage().instance().get(&DataKey::OrderCoop(order_id)).unwrap();
        if coop != assigned_coop {
            panic!("Unauthorized cooperative caller profile");
        }

        let total_amount: i128 = env.storage().instance().get(&DataKey::OrderAmount(order_id)).unwrap();
        let supplier: Address = env.storage().instance().get(&DataKey::OrderSupplier(order_id)).unwrap();

        // Calculate 20% logistics advance allocation
        let advance_share = (total_amount * 20) / 100;

        let token_client = token::Client::new(&env, &token_addr);
        // Disburse the advance portion directly to the whitelisted third-party logistics supplier
        token_client.transfer(&env.current_contract_address(), &supplier, &advance_share);

        env.storage().instance().set(&state_key, &1_u32); // State: AdvanceReleased
    }

    /// Step 3: LGU confirms delivery of agricultural produce, releasing the remaining 80% to the cooperative
    pub fn finalize_delivery(env: Env, lgu: Address, token_addr: Address, order_id: u32) {
        lgu.require_auth();

        let state_key = DataKey::OrderState(order_id);
        let current_state: u32 = env.storage().instance().get(&state_key).unwrap_or(3);
        if current_state != 1 {
            panic!("Order advance must be processed before final delivery settlement");
        }

        let total_amount: i128 = env.storage().instance().get(&DataKey::OrderAmount(order_id)).unwrap();
        let coop: Address = env.storage().instance().get(&DataKey::OrderCoop(order_id)).unwrap();
        
        let advance_share = (total_amount * 20) / 100;
        let remaining_balance = total_amount - advance_share;

        let token_client = token::Client::new(&env, &token_addr);
        // Dispatch the remaining payment balance directly to the cooperative's operating account
        token_client.transfer(&env.current_contract_address(), &coop, &remaining_balance);

        env.storage().instance().set(&state_key, &2_u32); // State: FullySettled
    }

    /// Read function to track order state lifecycles
    pub fn get_order_state(env: Env, order_id: u32) -> u32 {
        env.storage().instance().get(&DataKey::OrderState(order_id)).unwrap_or(3)
    }
}