use std::str::FromStr;
use tiny_keccak::{Hasher, Keccak};
use web3::types::{Address, CallRequest, Bytes, U256};
use web3::transports::WebSocket;
use web3::Web3;

fn fn_selector(signature: &str) -> [u8; 4] {
    let mut keccak = Keccak::v256();
    let mut out = [0u8; 32];
    keccak.update(signature.as_bytes());
    keccak.finalize(&mut out);
    [out[0], out[1], out[2], out[3]]
}

#[tokio::main]
async fn main() -> web3::Result<()> {
    // === config ===
    let endpoint = "https://methodical-side-voice.bsc.quiknode.pro/4cb8ff172bd075aab348ac75b9689c1ea72c997a/";
    let contract: Address = Address::from_str("0xF251F83e40a78868FcfA3FA4599Dad6494E46034")
        .expect("invalid address");

    // connect
    let transport = web3::transports::Http::new(endpoint)?;
    let web3 = web3::Web3::new(transport);

    println!("Calling contract at: {:?}", contract);

    // Call getTokenInfo(address) method
    let sel = fn_selector("getTokenInfo(address)"); // keccak256("getTokenInfo(address)")[0..4]

    // Token address from user
    let token_address: Address = Address::from_str("0x4444cb7251a2ae3c5a12d5eb1ad423681edb4fd1")
        .expect("invalid token address");

    // Encode the function selector + padded address parameter
    let mut calldata = Vec::with_capacity(4 + 32);
    calldata.extend_from_slice(&sel);
    // 32-byte left padded address
    let mut padded = [0u8; 32];
    padded[12..].copy_from_slice(&token_address.0);
    calldata.extend_from_slice(&padded);

    let data = Bytes(calldata);

    let call_req = CallRequest {
        from: None,
        to: Some(contract),
        gas: None,
        gas_price: None,
        value: None,
        data: Some(data.clone()),
        transaction_type: None,
        access_list: None,
        max_fee_per_gas: None,
        max_priority_fee_per_gas: None,
    };

    let raw_ret = web3.eth().call(call_req, None).await?;
    if raw_ret.0.is_empty() {
        println!("empty return (call might have reverted or returned nothing for getTokenInfo(address))");
    } else {
        // getTokenInfo returns 11 parameters, each 32 bytes (352 bytes total)
        let bytes = raw_ret.0;
        println!("Raw return data length: {} bytes", bytes.len());

        if bytes.len() >= 352 { // 11 * 32 bytes
            // Parse the 11 return values according to ABI spec
            let mut offset = 0;

            // 1. version (uint256)
            let version = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 2. tokenManager (address - last 20 bytes of the 32-byte word)
            let token_manager_bytes = &bytes[offset+12..offset+32]; // right-padded address
            let token_manager = Address::from_slice(token_manager_bytes);
            offset += 32;

            // 3. quote (address - last 20 bytes of the 32-byte word)
            let quote_bytes = &bytes[offset+12..offset+32];
            let quote = Address::from_slice(quote_bytes);
            offset += 32;

            // 4. lastPrice (uint256)
            let last_price = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 5. tradingFeeRate (uint256) - divide by 10,000 for actual rate
            let trading_fee_rate = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 6. minTradingFee (uint256)
            let min_trading_fee = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 7. launchTime (uint256)
            let launch_time = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 8. offers (uint256)
            let offers = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 9. maxOffers (uint256)
            let max_offers = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 10. funds (uint256)
            let funds = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 11. maxFunds (uint256)
            let max_funds = U256::from_big_endian(&bytes[offset..offset+32]);
            offset += 32;

            // 12. liquidityAdded (bool) - last byte of the 32-byte word
            let liquidity_added_raw = &bytes[offset+31..offset+32];
            let liquidity_added = liquidity_added_raw[0] != 0;

            // Display the token information
            println!("\n=== Token Information ===");
            println!("Token Address: {:?}", token_address);
            println!("Version: {}", version);
            println!("Token Manager: {:?}", token_manager);
            println!("Quote Token: {:?}", quote);
            if quote == Address::zero() {
                println!("Quote: BNB (native token)");
            } else {
                println!("Quote: BEP20 token at {:?}", quote);
            }
            println!("Last Price: {}", last_price);
            println!("Trading Fee Rate: {} ({}%)", trading_fee_rate, trading_fee_rate.as_u64() as f64 / 100.0);
            println!("Min Trading Fee: {}", min_trading_fee);
            println!("Launch Time: {} (timestamp)", launch_time);
            println!("Offers: {} / {} (remaining tokens)", offers, max_offers);
            println!("Funds Raised: {} / {} (in BNB or BEP20)", funds, max_funds);
            println!("Liquidity Added: {}", if liquidity_added { "Yes - Pancake pair created" } else { "No" });

        } else {
            println!("Unexpected return data length: {} bytes, expected 352 bytes", bytes.len());
            println!("Raw data: {:x?}", bytes);
        }
    }

    Ok(())
}
