use publicnode::{decode_ethereum_block, TransferSummary};
use serde_json::Value;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document: Value =
        serde_json::from_slice(include_bytes!("../tests/fixtures/ethereum-block.json"))?;
    let mut summary = TransferSummary::default();
    decode_ethereum_block(
        document
            .pointer("/result/transactions")
            .and_then(Value::as_array)
            .ok_or("synthetic fixture has no transactions")?,
        2_000.0,
        &mut summary,
    )?;
    println!("PublicNode synthetic sample");
    println!("Asset      >$1m   >$10m    Largest USD");
    println!(
        "ETH      {:>6} {:>7} {:>14.0}",
        summary.counts[0], summary.counts[1], summary.largest_usd
    );
    Ok(())
}
