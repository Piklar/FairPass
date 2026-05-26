#![cfg(test)]

use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{token, Address, Env};

fn setup_test() -> (
    Env,
    FairPassEscrowClient<'static>,
    Address, // Admin
    Address, // Seller
    Address, // Buyer
    token::Client<'static>, // USDC
    token::Client<'static>, // Ticket
) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, FairPassEscrow);
    let contract_client = FairPassEscrowClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);

    // Setup USDC Token
    let usdc_admin = Address::generate(&env);
    let usdc_contract = env.register_stellar_asset_contract(usdc_admin);
    let usdc_client = token::Client::new(&env, &usdc_contract);
    let usdc_admin_client = token::StellarAssetClient::new(&env, &usdc_contract);
    usdc_admin_client.mint(&buyer, &100); // Give buyer 100 USDC

    // Setup Ticket Token
    let ticket_admin = Address::generate(&env);
    let ticket_contract = env.register_stellar_asset_contract(ticket_admin);
    let ticket_client = token::Client::new(&env, &ticket_contract);
    let ticket_admin_client = token::StellarAssetClient::new(&env, &ticket_contract);
    ticket_admin_client.mint(&seller, &1); // Give seller 1 Authentic Ticket

    (
        env,
        contract_client,
        admin,
        seller,
        buyer,
        usdc_client,
        ticket_client,
    )
}

// TEST 1 (Happy path): MVP transaction executes successfully end-to-end
#[test]
fn test_happy_path_list_and_buy() {
    let (_env, contract, admin, seller, buyer, usdc, ticket) = setup_test();

    // Initialize with a Max Resale Price of 55
    contract.initialize(&admin, &ticket.address, &usdc.address, &55);

    // Seller lists ticket for 55 (Maximum allowed)
    contract.list_ticket(&seller, &55);
    
    // Ticket is escrowed
    assert_eq!(ticket.balance(&seller), 0);
    assert_eq!(ticket.balance(&contract.address), 1);

    // Buyer purchases ticket
    contract.buy_ticket(&buyer, &seller);

    // Verify final state
    assert_eq!(ticket.balance(&buyer), 1);      // Buyer got the authentic ticket
    assert_eq!(usdc.balance(&buyer), 45);       // Buyer spent 55 (100 - 55)
    assert_eq!(usdc.balance(&seller), 55);      // Seller received 55 USDC
}

// TEST 2 (Edge case): Failure scenario - Seller tries to price gouge (Scalping)
#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_price_exceeds_cap() {
    let (_env, contract, admin, seller, _, usdc, ticket) = setup_test();
    contract.initialize(&admin, &ticket.address, &usdc.address, &55);

    // Seller tries to list for 100 USDC (Scalping)
    contract.list_ticket(&seller, &100); // Should panic with PriceExceedsCap
}

// TEST 3 (State verification): Assert contract storage reflects correct state after listing
#[test]
fn test_state_verification_after_listing() {
    let (_env, contract, admin, seller, _, usdc, ticket) = setup_test();
    contract.initialize(&admin, &ticket.address, &usdc.address, &55);

    contract.list_ticket(&seller, &50);
    
    // Fetch state and assert
    let listing = contract.get_listing(&seller);
    assert_eq!(listing.price, 50);
}

// TEST 4 (Edge case): Failure scenario - Buyer has insufficient balance
#[test]
#[should_panic(expected = "Error(Contract, #5)")]
fn test_buyer_insufficient_funds() {
    let (env, contract, admin, seller, buyer, usdc, ticket) = setup_test();
    contract.initialize(&admin, &ticket.address, &usdc.address, &55);

    contract.list_ticket(&seller, &55);

    // Drain buyer's wallet to 50 USDC
    let usdc_admin = usdc.address.clone();
    let usdc_admin_client = token::StellarAssetClient::new(&env, &usdc_admin);
    usdc_admin_client.mint(&buyer, &0);
    env.mock_all_auths();
    usdc_admin_client.mint(&buyer, &50);

    // Buyer tries to buy a 55 USDC ticket with only 50 USDC
    contract.buy_ticket(&buyer, &seller); // Should panic with InsufficientFunds
}

// TEST 5 (Edge case): Failure scenario - Trying to buy a ticket that is not listed
#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_buy_non_existent_listing() {
    let (_env, contract, admin, seller, buyer, usdc, ticket) = setup_test();
    contract.initialize(&admin, &ticket.address, &usdc.address, &55);

    // Seller never calls list_ticket
    contract.buy_ticket(&buyer, &seller); // Should panic with ListingNotFound
}
