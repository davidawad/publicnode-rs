# publicnode-rs

Find the largest Ethereum transfers in the latest blocks, in dollars, from Rust with no API key.

![Transfers counted from an invented block](docs/showcase/showcase.png)

*Real output on invented sample data; more in [docs/showcase.md](docs/showcase.md).*

Blocking Rust client for [PublicNode](https://ethereum-rpc.publicnode.com)'s keyless Ethereum JSON-RPC endpoint: it scans recent blocks for large native ETH transfers and values them at a price you supply.

## Install

```toml
[dependencies]
publicnode = { git = "https://github.com/davidawad/publicnode-rs", tag = "v0.1.0" }
```

## Use

This example is mirrored by [examples/basic.rs](examples/basic.rs):

```rust,no_run
use publicnode::Client;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new()?;
    let (ethereum, source) = client.scan_ethereum(1, 2_000.0)?;
    println!("{}: {}", ethereum.vintage, source);
    Ok(())
}
```

The ETH/USD price is an argument because PublicNode does not publish one. The client needs no API key. Use `Client::with_cache_dir(path)` to opt into a caller-owned cache, or add `.offline(true)` to use that cache without network access. Cached responses expire after 60 seconds unless offline mode is enabled. Transient requests receive up to three attempts with exponential delay and jitter.

## Covered

`eth_blockNumber` and `eth_getBlockByNumber` at `https://ethereum-rpc.publicnode.com`. Token transfers are not counted. The decoder is public for reuse, and the fixture preserves the response shape with synthetic values.

## Terms

PublicNode's terms have not been reviewed for this client. Check them before you rely on the endpoint, and treat repeated HTTP 429 responses as a stop signal.

## Related crates

Use [`alloy`](https://crates.io/crates/alloy) for anything beyond this: it is the full Ethereum toolkit and works with any endpoint. This crate is a small blocking scanner for one question. Checked on crates.io 2026-12-24.

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). Unofficial: see [NOT-AFFILIATED.md](NOT-AFFILIATED.md).
