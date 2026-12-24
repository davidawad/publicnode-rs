use publicnode::Client;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let price_usd = std::env::args()
        .nth(1)
        .ok_or("usage: basic ETH_USD_PRICE")?;
    let client = Client::new()?;
    let (ethereum, source) = client.scan_ethereum(1, price_usd.parse()?)?;
    println!("{}: {}", ethereum.vintage, source);
    Ok(())
}
