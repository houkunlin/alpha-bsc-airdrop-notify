use crate::bool_str;
use chrono::{DateTime, Duration, Local, NaiveDateTime};
use lazy_static::lazy_static;
use reqwest::Client;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{HashMap};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::time::Instant;

// 仅以下7条链使用 Debot：ETH, BSC, Base, Solana, X Layer, Polygon, Arbitrum
const DEBOT_ALLOWED_CHAINS: [&str; 7] = ["1", "56", "8453", "501", "196", "137", "42161"];

lazy_static! {
    ///
    /// <code><pre>
    /// const chainMap = {
    ///                 '1': 'eth',
    ///                 '56': 'bsc',
    ///                 '137': 'polygon',
    ///                 '42161': 'arbitrum',
    ///                 '10': 'optimism',
    ///                 '8453': 'base',
    ///                 '43114': 'avalanche',
    ///                 '250': 'fantom',
    ///                 '25': 'cronos',
    ///                 '1101': 'polygon_zkevm',
    ///                 '324': 'zksync',
    ///                 '59144': 'linea',
    ///                 '7777777': 'zora',
    ///                 '534352': 'scroll',
    ///                 '81457': 'blast',
    ///                 '501': 'solana',
    ///                 '784': 'sui',
    ///                 '196': 'xlayer',
    ///                 'sui': 'sui'
    ///             };
    /// </pre></code>
    pub static ref CHAIN_NAME_MAPPING: HashMap<&'static str, &'static str> = {
        let mut map = HashMap::new();
        map.insert("1", "eth");
        map.insert("56", "bsc");
        map.insert("137", "polygon");
        map.insert("42161", "arbitrum");
        map.insert("10", "optimism");
        map.insert("8453", "base");
        map.insert("43114", "avalanche");
        map.insert("250", "fantom");
        map.insert("25", "cronos");
        map.insert("1101", "polygon_zkevm");
        map.insert("324", "zksync");
        map.insert("59144", "linea");
        map.insert("7777777", "zora");
        map.insert("534352", "scroll");
        map.insert("81457", "blast");
        map.insert("501", "solana");
        map.insert("784", "sui");
        map.insert("196", "xlayer");
        map.insert("sui", "sui");
        map
    };
}

/// 获取空投信息
///
/// # Arguments
///
/// * `client`:
///
/// returns: Result<String, Box<dyn Error, Global>>
///
/// # Examples
///
/// ```
///
/// ```
pub async fn get_alpha_data(client: &Client) -> Result<String, Box<dyn Error>> {
    // let base_url = "https://mock.apipost.net/mock/51059d41506e000";
    // return Ok("{\"airdrops\":[]}".to_string());
    let start = Instant::now();
    let base_url = "https://alpha123.uk";
    let response = client
        .get(format!("{}/api/data?fresh=1", base_url))
        .header("Referer", "https://alpha123.uk/zh/")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36")
        .send()
        .await?;
    let code = response.status();
    let text = response.text().await?;
    log::info!("[alpha]请求状态码 {} 请求耗时 {:?}", code, start.elapsed());
    Ok(text)
}
pub async fn get_alpha_price(client: &Client) -> Result<String, Box<dyn Error>> {
    // let base_url = "https://mock.apipost.net/mock/51059d41506e000";
    // return Ok("{\"airdrops\":[]}".to_string());
    let start = Instant::now();
    let base_url = "https://alpha123.uk";
    let response = client
        .get(format!("{}/api/price/?batch=today", base_url))
        .timeout(core::time::Duration::from_secs(2))
        .header("Referer", "https://alpha123.uk/zh/")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36")
        .send()
        .await?;
    let code = response.status();
    let text = response.text().await?;
    log::info!("[alpha]请求状态码 {} 请求耗时 {:?}", code, start.elapsed());
    Ok(text)
}
#[derive(Debug, Clone)]
pub enum NumberOrString {
    INT(i64),
    FLOAT(f64),
    String(String),
}

impl<'de> Deserialize<'de> for NumberOrString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        use serde::de::Error;

        let value = serde_json::Value::deserialize(deserializer)?;

        match value {
            serde_json::Value::Number(n) => {
                if n.is_f64() {
                    Ok(NumberOrString::FLOAT(n.as_f64().unwrap()))
                } else if n.is_i64() {
                    Ok(NumberOrString::INT(n.as_i64().unwrap()))
                } else {
                    Err(Error::custom("无效的数值"))
                }
            }
            serde_json::Value::String(s) => match s.parse::<i64>() {
                Ok(n) => Ok(NumberOrString::INT(n)),
                Err(_) => Ok(NumberOrString::String(s)),
            },
            _ => Err(Error::custom("期望数值或字符串")),
        }
    }
}

// 为方便使用，实现转换方法
impl NumberOrString {
    pub fn as_f32(&self) -> Option<f32> {
        match self {
            NumberOrString::INT(v) => Some(*v as f32),
            NumberOrString::FLOAT(v) => Some(*v as f32),
            NumberOrString::String(_) => None,
        }
    }
}

impl PartialEq for NumberOrString {
    fn eq(&self, other: &Self) -> bool {
        match self {
            NumberOrString::INT(v1) => match other {
                NumberOrString::INT(v2) => v1 == v2,
                _ => false,
            },
            NumberOrString::String(v1) => match other {
                NumberOrString::String(v2) => v1 == v2,
                _ => false,
            },
            NumberOrString::FLOAT(v1) => match other {
                NumberOrString::FLOAT(v2) => v1 == v2,
                _ => false,
            },
        }
    }
}

impl Serialize for NumberOrString {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            NumberOrString::INT(v) => serializer.serialize_i64(*v),
            NumberOrString::FLOAT(v) => serializer.serialize_f64(*v),
            NumberOrString::String(v) => serializer.serialize_str(v),
        }
    }
}

impl Display for NumberOrString {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            NumberOrString::INT(v) => f.write_fmt(format_args!("{}", v)),
            NumberOrString::FLOAT(v) => f.write_fmt(format_args!("{}", v)),
            NumberOrString::String(v) => f.write_fmt(format_args!("{}", v)),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AirdropList {
    pub airdrops: Vec<AirdropItem>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AirdropItem {
    /// 币名称
    pub token: String,
    /// 币网络
    pub name: String,
    /// 投放日期
    #[serde(default)]
    pub date: String,
    /// 投放时间
    #[serde(default)]
    pub time: String,
    /// 投放日期时间
    #[serde(skip)]
    pub datetime: Option<NaiveDateTime>,
    /// 投放阶段
    pub phase: i8,
    /// 语言
    #[serde(default)]
    pub language: String,
    /// 状态
    pub status: String,
    /// 期货上市
    #[serde(default)]
    pub futures_listed: bool,
    /// 系统时间
    #[serde(default)]
    pub system_timestamp: i64,
    /// 创建时间
    #[serde(default)]
    pub created_timestamp: i64,
    /// 更新时间
    #[serde(default)]
    pub updated_timestamp: i64,
    /// 所需积分
    pub points: NumberOrString,
    /// 空投数量
    pub amount: NumberOrString,
    /// 空投类型
    #[serde(rename = "type")]
    pub airdrop_type: String,
    /// 币合约地址
    #[serde(default)]
    pub contract_address: String,
    /// 链ID
    #[serde(default)]
    pub chain_id: String,
    /// 是否完成
    #[serde(default)]
    pub completed: bool,
    /// 有同音异义词
    #[serde(default)]
    pub has_homonym: bool,
    /// 现货上市
    #[serde(default)]
    pub spot_listed: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AirdropPriceResponse {
    pub success: bool,
    pub message: String,
    pub process_time: f32,
    pub total_tokens: i32,
    pub prices: HashMap<String, AirdropPriceItem>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AirdropPriceItem {
    pub token: String,
    #[serde(default)]
    pub price: f32,
    #[serde(default)]
    pub dex_price: f32,
}

impl AirdropPriceResponse {
    pub fn get_price(&self, token: &str, num: f32) -> Option<(f32, f32)> {
        match self.prices.get(token) {
            Some(price) => {
                let sum = price.price * num;
                if sum <= 0.0 {
                    None
                } else {
                    Some((price.price, sum))
                }
            }
            None => None,
        }
    }
    pub fn get_dex_price(&self, token: &str, num: f32) -> Option<(f32, f32)> {
        match self.prices.get(token) {
            Some(price) => {
                let sum = price.dex_price * num;
                if sum <= 0.0 {
                    None
                } else {
                    Some((price.dex_price, sum))
                }
            }
            None => None,
        }
    }
}

impl Display for AirdropItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "名称：{}，网络：{}，日期：{}，时间：{}，阶段：{}，语言：{}，状态：{}，所需积分：{}，空投数量：{}，空投类型：{}，币合约地址：{}，链ID：{}，有同音异义词：{}，现货上市：{}，期货上市：{}，是否完成：{}，创建时间：{}，更新时间：{}",
            self.token,
            self.name,
            self.date,
            self.time,
            self.phase,
            self.language,
            self.status,
            self.points,
            self.amount,
            self.get_type_str().unwrap_or(&self.airdrop_type),
            self.contract_address,
            self.chain_id,
            bool_str(self.has_homonym),
            bool_str(self.spot_listed),
            bool_str(self.futures_listed),
            bool_str(self.completed),
            self.get_created_timestamp_str().unwrap_or("".to_string()),
            self.get_updated_timestamp_str().unwrap_or("".to_string()),
        ))
    }
}

fn compared_string_markdown(old_str: &str, new_str: &str) -> String {
    if old_str == new_str {
        new_str.to_string()
    } else if old_str.is_empty() {
        format!("**--> {}**", new_str)
    } else if new_str.is_empty() {
        format!("**{} -->**", old_str)
    } else {
        format!("**{} --> {}**", old_str, new_str)
    }
}

fn compared_string_markdown1(old_str: &NumberOrString, new_str: &NumberOrString) -> String {
    match old_str {
        NumberOrString::INT(v1) => match new_str {
            NumberOrString::INT(v2) => {
                format!("**{} --> {}**", v1, v2)
            }
            NumberOrString::FLOAT(v2) => {
                format!("**{} --> {}**", v1, v2)
            }
            NumberOrString::String(v2) => {
                if v2.is_empty() {
                    format!("**{} -->**", v1)
                } else {
                    format!("**{} --> {}**", v1, v2)
                }
            }
        },
        NumberOrString::FLOAT(v1) => match new_str {
            NumberOrString::INT(v2) => {
                format!("**{} --> {}**", v1, v2)
            }
            NumberOrString::FLOAT(v2) => {
                format!("**{} --> {}**", v1, v2)
            }
            NumberOrString::String(v2) => {
                if v2.is_empty() {
                    format!("**{} -->**", v1)
                } else {
                    format!("**{} --> {}**", v1, v2)
                }
            }
        },
        NumberOrString::String(v1) => match new_str {
            NumberOrString::INT(v2) => {
                if v1.is_empty() {
                    format!("**--> {}**", v2)
                } else {
                    format!("**{} --> {}**", v1, v2)
                }
            }
            NumberOrString::FLOAT(v2) => {
                if v1.is_empty() {
                    format!("**--> {}**", v2)
                } else {
                    format!("**{} --> {}**", v1, v2)
                }
            }
            NumberOrString::String(v2) => compared_string_markdown(v1, v2),
        },
    }
}

impl AirdropItem {
    /// 获取空投名称
    pub fn get_airdrop_name(&self) -> String {
        if self.name.is_empty() {
            return self.token.clone();
        }
        if self.token.is_empty() {
            return self.name.clone();
        }
        format!("{} ({})", self.name, self.token)
    }

    pub fn get_key(&self) -> String {
        format!(
            "{}{}{}{}",
            self.token, self.name, self.phase, self.airdrop_type
        )
    }

    pub fn is_eq(&self, other: &AirdropItem) -> bool {
        self.token == other.token
            && self.name == other.name
            && self.phase == other.phase
            && self.airdrop_type == other.airdrop_type
    }

    pub fn get_type_str(&self) -> Option<&'static str> {
        if self.airdrop_type == "claim" {
            Some("优先领取")
        } else if self.airdrop_type == "grab" {
            Some("先到先得")
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn get_system_timestamp_str(&self) -> Option<String> {
        if let Some(time) = DateTime::from_timestamp_secs(self.system_timestamp) {
            Some(
                time.with_timezone(&Local)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
            )
        } else {
            None
        }
    }

    pub fn get_created_timestamp_str(&self) -> Option<String> {
        if let Some(time) = DateTime::from_timestamp_secs(self.created_timestamp) {
            Some(
                time.with_timezone(&Local)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
            )
        } else {
            None
        }
    }

    pub fn get_updated_timestamp_str(&self) -> Option<String> {
        if let Some(time) = DateTime::from_timestamp_secs(self.updated_timestamp) {
            Some(
                time.with_timezone(&Local)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
            )
        } else {
            None
        }
    }

    pub fn get_link_url(&self) -> String {
        let normalized_chain_id = self.chain_id.trim();
        let chain_name = CHAIN_NAME_MAPPING
            .get(&normalized_chain_id)
            .unwrap_or(&normalized_chain_id);

        let raw_contract = &self.contract_address;
        let is_evm_address = raw_contract.starts_with("0x");
        if normalized_chain_id == "784"
            || normalized_chain_id.to_lowercase() == "sui"
            || !DEBOT_ALLOWED_CHAINS.contains(&normalized_chain_id)
        {
            format!(
                "https://web3.okx.com/token/{}/{}",
                chain_name, raw_contract
            )
        } else {
            format!(
                "https://debot.ai/token/{}/245734_{}",
                chain_name,
                if is_evm_address {
                    raw_contract.to_lowercase()
                } else {
                    raw_contract.clone()
                }
            )
        }
    }

    pub fn to_text(&self, price_response: &AirdropPriceResponse, title: &str) -> String {
        let mut buf = String::new();
        buf.push_str("## ");
        buf.push_str(title);
        buf.push_str("\n\n");
        buf.push_str(&format!("名称：{}\n\n", self.get_airdrop_name()));
        // buf.push_str(&format!("网络：{}\n\n", self.name));
        match self.get_claim_datetime() {
            None => {
                buf.push_str(&format!("日期：{}\n\n", self.date));
                buf.push_str(&format!("时间：{}\n\n", self.time));
            }
            Some(claim_datetime) => {
                buf.push_str(&format!("日期：{}\n\n", claim_datetime.format("%Y-%m-%d")));
                buf.push_str(&format!("时间：{}\n\n", claim_datetime.format("%H:%M")));
            }
        }
        buf.push_str(&format!("阶段：{}\n\n", self.phase));
        buf.push_str(&format!(
            "领取方式：{}\n\n",
            self.get_type_str()
                .unwrap_or(&self.airdrop_type.to_uppercase())
        ));
        buf.push_str(&format!("状态：{}\n\n", self.status));
        buf.push_str(&format!("积分条件：{}\n\n", self.points));
        buf.push_str(&format!("空投数量：{}\n\n", self.amount));
        buf.push_str(&format!("现货上市：{}\n\n", bool_str(self.spot_listed)));
        buf.push_str(&format!("期货上市：{}\n\n", bool_str(self.futures_listed)));
        buf.push_str(&format!("有同音：{}\n\n", bool_str(self.has_homonym)));

        if let Some((price, sum)) =
            price_response.get_price(&self.token, self.amount.as_f32().unwrap_or(0.0f32))
        {
            buf.push_str(&format!(
                "交易所价格：${:.5} 预估价值 ${:.2}\n\n",
                price, sum
            ));
        }
        if let Some((price, sum)) =
            price_response.get_dex_price(&self.token, self.amount.as_f32().unwrap_or(0.0f32))
        {
            buf.push_str(&format!("链上价格：${:.5} 预估价值 ${:.2}\n\n", price, sum));
        }

        buf.push_str(&format!("已完成：{}\n\n", bool_str(self.completed)));

        if !self.chain_id.is_empty() && !self.contract_address.is_empty() {
            buf.push_str(&format!(
                "\n\n合约地址：{} [链上交易]({})\n\n",
                self.contract_address,
                self.get_link_url()
            ));
        }
        buf
    }

    pub fn get_compared_text(
        &self,
        price_response: &AirdropPriceResponse,
        old_obj: Option<&AirdropItem>,
    ) -> Option<String> {
        // if let Some(find) = db_list.iter().clone().find(|v| item.is_eq(v)) {
        if let Some(find) = old_obj {
            let mut is_changed = false;
            let new_airdrop_name = self.get_airdrop_name();
            let old_airdrop_name = find.get_airdrop_name();
            let mut buf = String::new();
            buf.push_str("## ");
            buf.push_str(&new_airdrop_name);
            if self.completed {
                buf.push_str(" 空投结束\n\n");
            } else {
                buf.push_str(" 空投信息变动\n\n");
            }
            if old_airdrop_name != new_airdrop_name {
                is_changed = true;
                buf.push_str(&format!(
                    "名称：{}\n\n",
                    compared_string_markdown(&old_airdrop_name, &new_airdrop_name)
                ));
            } else {
                buf.push_str(&format!("名称：{}\n\n", new_airdrop_name));
            }
            // if find.name != self.name {
            //     is_changed = true;
            //     buf.push_str(&format!(
            //         "网络：{}\n\n",
            //         compared_string_markdown(&find.name, &self.name)
            //     ));
            // } else {
            //     buf.push_str(&format!("网络：{}\n\n", self.name));
            // }

            match find.get_claim_datetime() {
                None => match self.get_claim_datetime() {
                    None => {
                        buf.push_str(&format!("日期：{}\n\n", self.date));
                        buf.push_str(&format!("时间：{}\n\n", self.time));
                    }
                    Some(claim_datetime) => {
                        is_changed = true;
                        buf.push_str(&format!(
                            "日期：{}\n\n",
                            compared_string_markdown(
                                &find.date,
                                &claim_datetime.format("%Y-%m-%d").to_string(),
                            )
                        ));
                        buf.push_str(&format!(
                            "时间：{}\n\n",
                            compared_string_markdown(
                                &find.time,
                                &claim_datetime.format("%H:%M").to_string(),
                            )
                        ));
                    }
                },
                Some(claim_datetime1) => match self.get_claim_datetime() {
                    None => {
                        is_changed = true;
                        buf.push_str(&format!(
                            "日期：{}\n\n",
                            compared_string_markdown(
                                &claim_datetime1.format("%Y-%m-%d").to_string(),
                                &self.date
                            )
                        ));
                        buf.push_str(&format!(
                            "时间：{}\n\n",
                            compared_string_markdown(
                                &claim_datetime1.format("%H:%M").to_string(),
                                &self.time
                            )
                        ));
                    }
                    Some(claim_datetime2) => {
                        if claim_datetime1 != claim_datetime2 {
                            is_changed = true;
                            buf.push_str(&format!(
                                "日期：{}\n\n",
                                compared_string_markdown(
                                    &claim_datetime1.format("%Y-%m-%d").to_string(),
                                    &claim_datetime2.format("%Y-%m-%d").to_string(),
                                )
                            ));
                            buf.push_str(&format!(
                                "时间：{}\n\n",
                                compared_string_markdown(
                                    &claim_datetime1.format("%H:%M").to_string(),
                                    &claim_datetime2.format("%H:%M").to_string(),
                                )
                            ));
                        } else {
                            buf.push_str(&format!(
                                "日期：{}\n\n",
                                claim_datetime2.format("%Y-%m-%d").to_string()
                            ));
                            buf.push_str(&format!(
                                "时间：{}\n\n",
                                claim_datetime2.format("%H:%M").to_string()
                            ));
                        }
                    }
                },
            }
            // if find.date != self.date {
            //     is_changed = true;
            //     buf.push_str(&format!(
            //         "日期：{}\n\n",
            //         compared_string_markdown(&find.date, &self.date)
            //     ));
            // } else {
            //     buf.push_str(&format!("日期：{}\n\n", self.date));
            // }
            // if find.time != self.time {
            //     is_changed = true;
            //     buf.push_str(&format!(
            //         "时间：{}\n\n",
            //         compared_string_markdown(&find.time, &self.time)
            //     ));
            // } else {
            //     buf.push_str(&format!("时间：{}\n\n", self.time));
            // }
            if find.phase != self.phase {
                is_changed = true;
                buf.push_str(&format!("阶段：**{} --> {}**\n\n", find.phase, self.phase));
            } else {
                buf.push_str(&format!("阶段：{}\n\n", self.phase));
            }
            if find.airdrop_type != self.airdrop_type {
                is_changed = true;
                buf.push_str(&format!(
                    "领取方式：{}\n\n",
                    compared_string_markdown(
                        find.get_type_str()
                            .unwrap_or(&find.airdrop_type.to_uppercase()),
                        self.get_type_str()
                            .unwrap_or(&self.airdrop_type.to_uppercase())
                    )
                ));
            } else {
                buf.push_str(&format!(
                    "领取方式：{}\n\n",
                    self.get_type_str()
                        .unwrap_or(&self.airdrop_type.to_uppercase())
                ));
            }
            if find.status != self.status {
                is_changed = true;
                buf.push_str(&format!(
                    "状态：{}\n\n",
                    compared_string_markdown(&find.status, &self.status)
                ));
            } else {
                buf.push_str(&format!("状态：{}\n\n", self.status));
            }
            if find.points != self.points {
                is_changed = true;
                buf.push_str(&format!(
                    "积分条件：{}\n\n",
                    compared_string_markdown1(&find.points, &self.points)
                ));
            } else {
                buf.push_str(&format!("积分条件：{}\n\n", self.points));
            }
            if find.amount != self.amount {
                is_changed = true;
                buf.push_str(&format!(
                    "空投数量：{}\n\n",
                    compared_string_markdown1(&find.amount, &self.amount)
                ));
            } else {
                buf.push_str(&format!("空投数量：{}\n\n", self.amount));
            }
            if find.spot_listed != self.spot_listed {
                is_changed = true;
                buf.push_str(&format!(
                    "现货上市：**{} --> {}**\n\n",
                    bool_str(find.spot_listed),
                    bool_str(self.spot_listed)
                ));
            } else {
                buf.push_str(&format!("现货上市：{}\n\n", bool_str(self.spot_listed)));
            }
            if find.futures_listed != self.futures_listed {
                is_changed = true;
                buf.push_str(&format!(
                    "期货上市：**{} --> {}**\n\n",
                    bool_str(find.futures_listed),
                    bool_str(self.futures_listed)
                ));
            } else {
                buf.push_str(&format!("期货上市：{}\n\n", bool_str(self.futures_listed)));
            }
            if find.has_homonym != self.has_homonym {
                is_changed = true;
                buf.push_str(&format!(
                    "有同音：**{} --> {}**\n\n",
                    bool_str(find.has_homonym),
                    bool_str(self.has_homonym)
                ));
            } else {
                buf.push_str(&format!("有同音：{}\n\n", bool_str(self.has_homonym)));
            }
            if let Some((price, sum)) =
                price_response.get_price(&self.token, self.amount.as_f32().unwrap_or(0.0f32))
            {
                buf.push_str(&format!(
                    "交易所价格：${:.5} 预估价值 ${:.2}\n\n",
                    price, sum
                ));
            }
            if let Some((price, sum)) =
                price_response.get_dex_price(&self.token, self.amount.as_f32().unwrap_or(0.0f32))
            {
                buf.push_str(&format!("链上价格：${:.5} 预估价值 ${:.2}\n\n", price, sum));
            }
            if find.completed != self.completed {
                is_changed = true;
                buf.push_str(&format!(
                    "已完成：**{} --> {}**\n\n",
                    bool_str(find.completed),
                    bool_str(self.completed)
                ));
            } else {
                buf.push_str(&format!("已完成：{}\n\n", bool_str(self.completed)));
            }
            if !self.chain_id.is_empty() && !self.contract_address.is_empty() {
                buf.push_str(&format!(
                    "\n\n合约地址：{} [链上交易]({})\n\n",
                    self.contract_address,
                    self.get_link_url()
                ));
            }
            if is_changed { Some(buf) } else { None }
        } else {
            if let Some(claim_datetime) = self.get_claim_datetime() {
                let time = Local::now().naive_local();
                if claim_datetime < time {
                    // 已经过了领取时间
                    None
                } else {
                    // 新空投
                    Some(self.to_text(
                        price_response,
                        &format!("{} 新空投", self.get_airdrop_name()),
                    ))
                }
            } else {
                // 新空投
                Some(self.to_text(
                    price_response,
                    &format!("{} 新空投", self.get_airdrop_name()),
                ))
            }
        }
    }

    pub fn calc_claim_datetime(&mut self) {
        self.datetime = self.get_claim_datetime();
    }

    pub fn get_claim_datetime(&self) -> Option<NaiveDateTime> {
        if self.date.is_empty() || self.time.is_empty() {
            return None;
        }
        if let Some(datetime) = self.datetime {
            return Some(datetime);
        }
        let datetime_str = format!("{} {}", self.date, self.time);
        let result = NaiveDateTime::parse_from_str(&datetime_str, "%Y-%m-%d %H:%M");
        match result {
            Ok(datetime) => {
                // if datetime < Local::now() {
                //     log::error!("解析时间失败: {} 时间已过期", datetime_str);
                //     return None;
                // }
                if self.phase <= 1 {
                    Some(datetime)
                } else {
                    // 第二阶段的领取时间比第一阶段晚 18 个小时
                    Some(datetime + Duration::hours(18))
                }
            }
            Err(e) => {
                log::error!("解析时间失败: {} --> {:?}", datetime_str, e);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(test)]
    fn mock_data() -> AirdropItem {
        AirdropItem {
            token: "".to_string(),
            name: "".to_string(),
            date: "2025-10-07".to_string(),
            time: "22:00".to_string(),
            datetime: None,
            phase: 1,
            language: "".to_string(),
            status: "".to_string(),
            futures_listed: false,
            system_timestamp: 0,
            created_timestamp: 0,
            updated_timestamp: 0,
            points: NumberOrString::INT(5),
            amount: NumberOrString::INT(5),
            airdrop_type: "".to_string(),
            contract_address: "".to_string(),
            chain_id: "".to_string(),
            completed: false,
            has_homonym: false,
            spot_listed: false,
        }
    }

    #[test]
    fn test_parse_time1() {
        let mut item = mock_data();
        item.phase = 1;
        let option = item.get_claim_datetime();
        assert_eq!(option.is_none(), false);
        match option {
            None => {}
            Some(time) => {
                let string = time.format("%Y-%m-%d %H:%M").to_string();
                assert_eq!(string, "2025-10-07 22:00");
            }
        }
    }
    #[test]
    fn test_parse_time2() {
        let mut item = mock_data();
        item.phase = 2;
        let option = item.get_claim_datetime();
        assert_eq!(option.is_none(), false);
        match option {
            None => {}
            Some(time) => {
                let string = time.format("%Y-%m-%d %H:%M").to_string();
                assert_eq!(string, "2025-10-08 16:00");
            }
        }
    }
    #[test]
    fn test_parse_time3() {
        let mut item = mock_data();
        item.phase = 1;
        item.completed = true;
        let option = item.get_claim_datetime();
        assert_eq!(option.is_none(), false);
    }
    #[test]
    fn test_parse_time4() {
        let mut item = mock_data();
        item.phase = 1;
        item.completed = false;
        item.date = "".to_string();
        let option = item.get_claim_datetime();
        assert_eq!(option.is_none(), true);
    }
    #[test]
    fn test_parse_time6() {
        let mut item = mock_data();
        item.phase = 1;
        item.completed = false;
        item.date = "".to_string();
        let option = item.get_claim_datetime();
        assert_eq!(option.is_none(), true);
        println!("{}", Local::now().naive_local());
        println!("{}", Local::now().naive_local().format("%Y-%m-%d %H:%M"));
    }

    #[test]
    fn test_parse_time7() {
        let t1 = NaiveDateTime::parse_from_str("2025-01-01 12:00", "%Y-%m-%d %H:%M").unwrap();
        let t2 = NaiveDateTime::parse_from_str("2025-01-01 12:00", "%Y-%m-%d %H:%M").unwrap();
        let t3 = NaiveDateTime::parse_from_str("2025-01-01 12:01", "%Y-%m-%d %H:%M").unwrap();
        // let t3 = NaiveDateTime::parse_from_str("2025-01-01 12:00:00", "%Y-%m-%d %H:%M").unwrap();
        // let t4 = NaiveDateTime::parse_from_str("2025-01-01 12:00:01", "%Y-%m-%d %H:%M").unwrap();

        assert_eq!(t1 == t2, true);
        assert_eq!(t1 != t3, true);
        // assert_eq!(t1 == t3, true);
        // assert_eq!(t1 == t4, true);
        // assert_eq!(t2 == t3, true);
        // assert_eq!(t2 == t4, true);
        // assert_eq!(t3 == t4, true);
    }

    #[tokio::test]
    async fn test_get_alpha_price() {
        let client = Client::new();
        let price = get_alpha_price(&client).await.unwrap();
        // {"success":true,"message":"Fetched today airdrop prices successfully","process_time":0.057,"total_tokens":3,"prices":{"TYCOON":{"token":"TYCOON","price":0,"dex_price":0},"KITE":{"token":"KITE","price":0.07253,"dex_price":0.07298391388324334},"TITN":{"token":"TITN","price":0,"dex_price":0.05213866725699632}},"timestamp":1762218531}
        println!("{}", price);
    }

    #[test]
    fn test_parse_alpha_price() {
        let price = "{\
            \"success\":true,\
            \"message\":\"Fetched today airdrop prices successfully\",\
            \"process_time\":0.057,\
            \"total_tokens\":3,\
            \"prices\":{\
                \"TYCOON\":{\"token\":\"TYCOON\",\"price\":0,\"dex_price\":0},\
                \"KITE\":{\"token\":\"KITE\",\"price\":0.07253,\"dex_price\":0.07298391388324334},\
                \"TITN\":{\"token\":\"TITN\",\"price\":0,\"dex_price\":0.05213866725699632}\
            },\
            \"timestamp\":1762218531\
        }";
        let price: AirdropPriceResponse = serde_json::from_str(price).unwrap();
        assert_eq!(price.success, true);
        assert_eq!(price.message, "Fetched today airdrop prices successfully");
        assert_eq!(price.process_time, 0.057);
        assert_eq!(price.total_tokens, 3);
        assert_eq!(price.prices.len(), 3);
        assert_eq!(price.prices.get("TYCOON").unwrap().token, "TYCOON");
        assert_eq!(price.prices.get("TYCOON").unwrap().price, 0.0);
        assert_eq!(price.prices.get("TYCOON").unwrap().dex_price, 0.0);
        assert_eq!(price.prices.get("KITE").unwrap().token, "KITE");
        assert_eq!(price.prices.get("KITE").unwrap().price, 0.07253);
        assert_eq!(
            price.prices.get("KITE").unwrap().dex_price,
            0.07298391388324334
        );
        assert_eq!(price.prices.get("TITN").unwrap().token, "TITN");
        assert_eq!(price.prices.get("TITN").unwrap().price, 0.0);
        assert_eq!(
            price.prices.get("TITN").unwrap().dex_price,
            0.05213866725699632
        );
    }
}
