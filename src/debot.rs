use reqwest::Client;
use serde::Deserialize;
use std::error::Error;
use std::time::Instant;

///
///
/// # Arguments
///
/// * `client`:
/// * `contract_address`:
///
/// returns: Result<String, Box<dyn Error, Global>>
/// <code><pre>
/// {
///   "code": 0,
///   "description": "success",
///   "data": {
///     "chain": "bsc",
///     "token": "0xd6b48ccf41a62eb3891e58d0f006b19b01d50cca",
///     "metrics": {
///       "12h": {
///         "percent": -0.0918646519129017,
///         "volume": 6537719.29834896,
///         "buy_volume": 3244539.69452885,
///         "sell_volume": 3293179.60382011,
///         "buy_count": 7394,
///         "sell_count": 22407,
///         "buy_wallets": 1338,
///         "sell_wallets": 1289
///       },
///       "1h": {
///         "percent": 0.00223419184243972,
///         "volume": 207812.336860724,
///         "buy_volume": 104093.104981075,
///         "sell_volume": 103719.231879648,
///         "buy_count": 229,
///         "sell_count": 319,
///         "buy_wallets": 129,
///         "sell_wallets": 224
///       },
///       "24h": {
///         "percent": -0.130477862376422,
///         "volume": 12626908.3708433,
///         "buy_volume": 6278782.34629759,
///         "sell_volume": 6348126.02454573,
///         "buy_count": 11852,
///         "sell_count": 25923,
///         "buy_wallets": 1757,
///         "sell_wallets": 1715
///       },
///       "5m": {
///         "percent": 0.00295160344086073,
///         "volume": 16495.8956549249,
///         "buy_volume": 8364.4845291242,
///         "sell_volume": 8131.41112580074,
///         "buy_count": 10,
///         "sell_count": 18,
///         "buy_wallets": 8,
///         "sell_wallets": 14
///       },
///       "6h": {
///         "percent": -0.063892802029452,
///         "volume": 3516450.13794923,
///         "buy_volume": 1741491.02683211,
///         "sell_volume": 1774959.11111712,
///         "buy_count": 4329,
///         "sell_count": 17801,
///         "buy_wallets": 750,
///         "sell_wallets": 785
///       }
///     },
///     "holders": 132081,
///     "liquidity": 1284562.55482514,
///     "total_liquidity": 1297719.56393669,
///     "mkt_cap": 214695479,
///     "fdv": 214695479,
///     "price": 0.214695479,
///     "social_info": {
///       "description": "",
///       "discord": "",
///       "logo": "https://s2.coinmarketcap.com/static/img/coins/128x128/34377.png",
///       "logo_cache": "https://rs.debot.ai/logo/0xd6b48ccf41a62eb3891e58d0f006b19b01d50cca.png",
///       "logo_cache_expire_time": 1759300816,
///       "logo_dx": "https://dd.dexscreener.com/ds-data/tokens/bsc/0xd6b48ccf41a62eb3891e58d0f006b19b01d50cca.png?key=b70eee",
///       "telegram": "",
///       "twitter": "https://x.com/Seraph_global/status/1934973545513467965",
///       "updateDx": true,
///       "update_time": 1754656720,
///       "updatedDxAt": "2025-09-24T07:40:16.797Z",
///       "website": "https://abdao.it.com/"
///     },
///     "update_time": 1759065684
///   }
// }
/// </pre></code>
/// # Examples
///
/// ```
///
/// ```
pub async fn get_token_market_metrics(
    client: &Client,
    contract_address: &str,
) -> Result<String, Box<dyn Error>> {
    // let base_url = "https://mock.apipost.net/mock/51059d41506e000";
    // return Ok("{\"airdrops\":[]}".to_string());
    let start = Instant::now();
    let response = client
        .get(format!("https://debot.ai/api/dashboard/token/market/metrics?chain=bsc&token={}", contract_address))
        .header("Referer", format!("https://debot.ai/token/bsc/245734_{}", contract_address))
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36")
        .send()
        .await?;
    let code = response.status();
    let text = response.text().await?;
    log::info!("[debot]请求状态码 {} 请求耗时 {:?}", code, start.elapsed());
    Ok(text)
}

pub async fn get_token_market_metrics_data(
    client: &Client,
    contract_address: &str,
) -> Result<DebotBody, Box<dyn Error>> {
    match get_token_market_metrics(client, contract_address).await {
        Ok(text) => match serde_json::from_str::<DebotWrapper>(&text) {
            Ok(wrapper) => Ok(wrapper.data),
            Err(e) => Err(Box::new(e)),
        },
        Err(e) => Err(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct DebotWrapper {
    pub data: DebotBody,
}

#[derive(Debug, Deserialize)]
pub struct DebotBody {
    /// 持有者
    pub holders: i32,
    /// 单价
    pub price: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn test_get_token_market_metrics() {
        println!("{}", uuid::Uuid::new_v4().to_string());
        let client = Client::new();
        let contract_address = "0x783c3f003f172c6ac5ac700218a357d2d66ee2a2";
        println!(
            "{}",
            format!(
                "https://debot.ai/api/dashboard/token/market/metrics?chain=bsc&token={}",
                contract_address
            )
        );
        let metrics = get_token_market_metrics(&client, contract_address)
            .await
            .unwrap();
        println!("{}", metrics);
        let metrics1 = get_token_market_metrics_data(&client, contract_address)
            .await
            .unwrap();
        println!("{:?}", metrics1);
    }

}