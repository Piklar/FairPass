#![no_std]
use soroban_sdk::{contracterror, panic_with_error, Env};
use soroban_sdk::{contract, contractimpl, contracttype, token, Address};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    PriceExceedsCap = 3,
    ListingNotFound = 4,
    InsufficientFunds = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    TicketToken,
    UsdcToken,
    MaxResalePrice,
    Listing(Address), // Maps a Seller's Address to their Listing
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Listing {
    pub price: i128,
}

#[contract]
pub struct FairPassEscrow;

#[contractimpl]
impl FairPassEscrow {
    /// Initializes the marketplace for a specific event's ticket.
    pub fn initialize(
        env: Env,
        admin: Address,
        ticket_token: Address,
        usdc_token: Address,
        max_resale_price: i128,
    ) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic_with_error!(&env, Error::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::TicketToken, &ticket_token);
        env.storage().instance().set(&DataKey::UsdcToken, &usdc_token);
        env.storage().instance().set(&DataKey::MaxResalePrice, &max_resale_price);
    }

    /// Lists an authentic ticket for sale. 
    /// Enforces the anti-scalping price limit and escrows the ticket.
    pub fn list_ticket(env: Env, seller: Address, price: i128) {
        seller.require_auth();

        if !env.storage().instance().has(&DataKey::Admin) {
            panic_with_error!(&env, Error::NotInitialized);
        }

        let max_price = env.storage().instance().get::<_, i128>(&DataKey::MaxResalePrice).unwrap();
        
        // Anti-scalping check
        if price > max_price {
            panic_with_error!(&env, Error::PriceExceedsCap);
        }

        let ticket_addr = env.storage().instance().get::<_, Address>(&DataKey::TicketToken).unwrap();
        let ticket_client = token::Client::new(&env, &ticket_addr);

        // Escrow the ticket (Fails if they don't actually own the authentic ticket)
        ticket_client.transfer(&seller, &env.current_contract_address(), &1);

        // Record the listing
        env.storage().instance().set(&DataKey::Listing(seller.clone()), &Listing { price });
    }

    /// Executes the atomic swap. 
    /// Ensures the buyer gets the real ticket and the seller gets the capped USDC amount.
    pub fn buy_ticket(env: Env, buyer: Address, seller: Address) {
        buyer.require_auth();

        let listing_key = DataKey::Listing(seller.clone());
        let listing: Listing = env.storage().instance().get(&listing_key).unwrap_or_else(|| {
            panic_with_error!(&env, Error::ListingNotFound);
        });

        let usdc_addr = env.storage().instance().get::<_, Address>(&DataKey::UsdcToken).unwrap();
        let usdc_client = token::Client::new(&env, &usdc_addr);

        let ticket_addr = env.storage().instance().get::<_, Address>(&DataKey::TicketToken).unwrap();
        let ticket_client = token::Client::new(&env, &ticket_addr);

        // Check buyer balance
        if usdc_client.balance(&buyer) < listing.price {
            panic_with_error!(&env, Error::InsufficientFunds);
        }

        // 1. Transfer USDC from Buyer to Seller
        usdc_client.transfer(&buyer, &seller, &listing.price);

        // 2. Transfer Authentic Ticket from Contract to Buyer
        ticket_client.transfer(&env.current_contract_address(), &buyer, &1);

        // 3. Remove listing after successful swap
        env.storage().instance().remove(&listing_key);
    }

    /// Read-only function to view a listing
    pub fn get_listing(env: Env, seller: Address) -> Listing {
        env.storage().instance().get(&DataKey::Listing(seller)).unwrap_or_else(|| {
            panic_with_error!(&env, Error::ListingNotFound);
        })
    }
}
