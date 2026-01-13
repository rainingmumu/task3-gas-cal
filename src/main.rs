use ethers::prelude::*;
use std::convert::TryFrom;
use ethers::utils::format_units; // Import utility to format units (Wei -> Gwei/Ether)

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Connect to the Arbitrum Sepolia Testnet
    let rpc_url = "https://sepolia-rollup.arbitrum.io/rpc";
    let provider = Provider::<Http>::try_from(rpc_url)?;

    println!("Connecting to Arbitrum Sepolia to fetch gas prices...");

    // -------------------------------------------------------------
    // TASK: Calculate Estimated Gas Fee for a Standard Transfer
    // -------------------------------------------------------------

    // 2. Get Real-time Gas Price
    // We ask the blockchain: "How much does 1 unit of gas cost right now?"
    let gas_price = provider.get_gas_price().await?;

    // 3. Define Gas Limit for a Standard Transfer
    // Industry standard for a basic ETH transfer is always 21,000 units.
    let gas_limit = 21000;

    // 4. Calculate Total Estimated Fee
    // Formula: Fee = Gas Price * Gas Limit
    // Note: The result is in 'Wei' (the smallest unit of Ether).
    let total_fee_wei = gas_price * gas_limit;

    // -------------------------------------------------------------
    // OUTPUT RESULTS
    // -------------------------------------------------------------
    
    // We convert Wei to 'Gwei' for better readability (1 Gwei = 10^9 Wei)
    // format_units returns a String.
    let gas_price_gwei = format_units(gas_price, "gwei")?;
    let total_fee_eth = format_units(total_fee_wei, "ether")?;

    println!("--------------------------------------------------");
    println!("Gas Fee Estimation (Standard Transfer)");
    println!("--------------------------------------------------");
    println!("1. Standard Gas Limit : {} units", gas_limit);
    println!("2. Real-time Gas Price: {} Wei ({} Gwei)", gas_price, gas_price_gwei);
    println!("--------------------------------------------------");
    println!("Estimated Total Fee: {} Wei", total_fee_wei);
    println!("In ETH             : {} ETH", total_fee_eth);
    println!("--------------------------------------------------");

    Ok(())
}
