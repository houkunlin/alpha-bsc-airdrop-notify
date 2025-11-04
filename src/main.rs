mod alpha;
mod config;
mod debot;
mod dingding;
mod wecom;

use crate::alpha::{
    get_alpha_data, get_alpha_price, AirdropItem, AirdropList, AirdropPriceResponse, NumberOrString,
};
use crate::config::{AppConfig, DingdingConfig, WecomConfig};
use crate::debot::get_token_market_metrics_data;
use crate::dingding::notify_dingding;
use crate::wecom::notify_wecom;
use chrono::Local;
use clap::Parser;
use console::Term;
use log::LevelFilter;
use reqwest::Client;
use std::collections::HashMap;
use std::error::Error;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{env, fs};
use sysinfo::{Pid, System};
use tokio::time::sleep;

#[derive(Debug, Parser)]
#[command(version, about = "Alpha BSC 空投通知", long_about = None, author = "侯坤林 <houkunlin@aliyun.com>",
)]
struct Cli {
    /// 输出调试日志信息
    #[arg(long, default_value = "false")]
    debug: bool,
    /// 企业微信机器人KEY
    #[arg(long)]
    wecom_bot_key: Option<String>,
    /// 钉钉群机器人Token
    #[arg(long)]
    dingding_bot_token: Option<String>,
    /// 钉钉群机器人安全密码
    #[arg(long)]
    dingding_bot_secret: Option<String>,
    /// 测试通知
    #[arg(long, default_value = "false")]
    test: bool,
    // /// 文件
    // #[arg()]
    // inputs: Vec<PathBuf>,
}

#[allow(dead_code)]
fn wait_for_key_press() {
    let term = Term::stdout();
    println!("\n按任意键结束程序...");
    term.read_key().unwrap(); // 读取单个按键
}

fn setup_logger(debug: bool) {
    if env::var("RUST_LOG").is_err() {
        unsafe {
            env::set_var("RUST_LOG", "info");
        }
    }
    let mut builder = env_logger::Builder::from_default_env();

    if debug {
        // 强制覆盖显示调试日志
        builder.filter_level(LevelFilter::Trace);
    }

    builder
        .format(|buf, record| {
            let level = record.level();
            let level_style = match level {
                log::Level::Error => console::style(level.as_str()).red(),
                log::Level::Warn => console::style(level.as_str()).yellow(),
                log::Level::Info => console::style(level.as_str()).green(),
                log::Level::Debug => console::style(level.as_str()).blue(),
                log::Level::Trace => console::style(level.as_str()).cyan(),
            };

            writeln!(
                buf,
                "[{} {:<5}] {}",
                Local::now().format("%Y-%m-%d %H:%M:%S%.3f %Z"), // 本地时间带时区
                level_style,
                record.args()
            )
        })
        .format_module_path(false)
        .format_target(false)
        .init();
}

fn bool_str(b: bool) -> &'static str {
    if b { "是" } else { "否" }
}

fn read_alpha_data_cache() -> Vec<AirdropItem> {
    let path_buf = PathBuf::from(".cache.json");
    if path_buf.exists() && path_buf.is_file() {
        if let Ok(text) = fs::read_to_string(path_buf) {
            if let Ok(l) = serde_json::from_str::<AirdropList>(&text) {
                return l.airdrops;
            }
        }
    }
    vec![]
}
fn write_alpha_data_cache(text: &str) {
    let path_buf = PathBuf::from(".cache.json");
    if let Err(e) = fs::write(path_buf, text) {
        log::error!("Unable to write cache file: {}", e);
    }
}

fn get_sleep_duration_seconds(seconds: i64, default: u64) -> u64 {
    if seconds >= 0 {
        if seconds <= 30 {
            5
        } else if seconds <= 120 {
            10
        } else if seconds <= 300 {
            60
        } else if seconds <= 600 {
            2 * 60
        } else if seconds <= 3600 {
            5 * 60
        } else {
            default
        }
    } else {
        if seconds >= -30 {
            5
        } else if seconds >= -120 {
            10
        } else if seconds >= -300 {
            60
        } else if seconds >= -3600 {
            5 * 60
        } else {
            default
        }
    }
}

fn is_need_notify(notify_time_cache: &mut HashMap<String, i64>, minutes: i64, key: &str) -> bool {
    if minutes > 0 {
        for i in [5, 10, 20, 30, 60, 120] {
            if minutes <= i {
                let need_notify = if let Some(value) = notify_time_cache.remove(key) {
                    value != i
                } else {
                    true
                };
                notify_time_cache.insert(key.to_string(), i);
                return need_notify;
            }
        }
    } else {
        // 清理
        notify_time_cache.remove(key);
    }
    false
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Copyright (c) 2025 houkunlin All rights reserved.");
    // let args: Vec<_> = env::args().collect();
    // if args.len() <= 1 {
    //     println!("\n没有传入任何参数，请使用 -h 命令查看参数说明");
    //     wait_for_key_press();
    //     return Ok(());
    // }
    let cli = Cli::parse();
    setup_logger(cli.debug);

    let app_config = if cli.wecom_bot_key.is_none() && cli.dingding_bot_token.is_none() {
        match AppConfig::load() {
            Ok(config) => config,
            Err(_) => {
                log::info!("请填写企业微信机器人KEY或者钉钉机器人Token");
                return Ok(());
            }
        }
    } else {
        AppConfig {
            wecom: cli.wecom_bot_key.map(|v| vec![WecomConfig { key: v }]),
            dingding: cli.dingding_bot_token.map(|v| {
                vec![DingdingConfig {
                    token: v,
                    secret: cli.dingding_bot_secret,
                }]
            }),
        }
    };
    if (app_config.wecom.is_none() || app_config.wecom.as_ref().unwrap().is_empty())
        && (app_config.dingding.is_none() || app_config.dingding.as_ref().unwrap().is_empty())
    {
        log::info!("请填写企业微信机器人KEY或者钉钉机器人Token");
        return Ok(());
    }

    let client = Client::new();
    if cli.test {
        notify_webhook(
            &client,
            &app_config,
            "Alpha BSC Airdrop Notify 空投通知测试",
        )
        .await;
        return Ok(());
    }

    let mut sys = System::new();
    // 刷新当前进程的特定信息
    let current_pid = Pid::from(std::process::id() as usize);

    let mut db_list: Vec<AirdropItem> = read_alpha_data_cache();
    let mut notify_time_cache: HashMap<String, i64> = HashMap::new();
    loop {
        let mut sleep_duration = 10 * 60;
        let start = Instant::now();

        let airdrop_price_response = if let Ok(json) = get_alpha_price(&client).await {
            if let Ok(data) = serde_json::from_str::<AirdropPriceResponse>(&json) {
                data
            } else {
                AirdropPriceResponse {
                    success: false,
                    message: "".to_string(),
                    process_time: 0.0,
                    total_tokens: 0,
                    prices: Default::default(),
                }
            }
        } else {
            AirdropPriceResponse {
                success: false,
                message: "".to_string(),
                process_time: 0.0,
                total_tokens: 0,
                prices: Default::default(),
            }
        };

        match get_alpha_data(&client).await {
            Ok(text) => {
                write_alpha_data_cache(&text);
                match serde_json::from_str::<AirdropList>(&text) {
                    Ok(airdrop_list) => {
                        let mut airdrops = airdrop_list.airdrops;
                        if !db_list.is_empty() {
                            let now = Local::now().naive_local();
                            for item in airdrops.iter_mut() {
                                // 提前计算领取时间
                                item.calc_claim_datetime();
                                log::info!("{}", item);
                                if let Some(text) = item.get_compared_text(
                                    &airdrop_price_response,
                                    db_list.iter().clone().find(|v| item.is_eq(v)),
                                ) {
                                    // 空投信息变动通知
                                    log::info!("{}", text.replace("\n\n", "\n"));
                                    notify_webhook(&client, &app_config, &text).await;
                                }
                                // 空投领取时间预告通知
                                if let Some(claim_datetime) = item.get_claim_datetime() {
                                    let time_delta = claim_datetime.signed_duration_since(now);
                                    sleep_duration = get_sleep_duration_seconds(
                                        time_delta.num_seconds(),
                                        sleep_duration,
                                    );
                                    let minutes = time_delta.num_minutes();
                                    if is_need_notify(
                                        &mut notify_time_cache,
                                        minutes,
                                        &item.get_key(),
                                    ) {
                                        // 发送通知
                                        let mut buf = if minutes / 60 == 0 {
                                            item.to_text(
                                                &airdrop_price_response,
                                                &format!(
                                                    "{} 空投预告（{}分钟后）",
                                                    item.get_airdrop_name(),
                                                    minutes % 60
                                                ),
                                            )
                                        } else {
                                            item.to_text(
                                                &airdrop_price_response,
                                                &format!(
                                                    "{} 空投预告（{}小时{}分钟后）",
                                                    item.get_airdrop_name(),
                                                    minutes / 60,
                                                    minutes % 60
                                                ),
                                            )
                                        };
                                        // match get_token_market_metrics_data(
                                        //     &client,
                                        //     &item.contract_address,
                                        // )
                                        // .await
                                        // {
                                        //     Ok(data) => {
                                        //         buf.push_str("\n\n");
                                        //         buf.push_str(&format!(
                                        //             "单价：{}U/{}\n\n",
                                        //             data.price, item.token
                                        //         ));
                                        //         match &item.amount {
                                        //             NumberOrString::INT(v) => {
                                        //                 buf.push_str(&format!(
                                        //                     "预估价值：{:.3}U\n\n",
                                        //                     data.price * *v as f64
                                        //                 ));
                                        //             }
                                        //             NumberOrString::FLOAT(v) => {
                                        //                 buf.push_str(&format!(
                                        //                     "预估价值：{:.3}U\n\n",
                                        //                     data.price * *v as f64
                                        //                 ));
                                        //             }
                                        //             NumberOrString::String(v) => {
                                        //                 buf.push_str(&format!(
                                        //                     "预估价值：{}(无法计算)\n\n",
                                        //                     v
                                        //                 ));
                                        //             }
                                        //         }
                                        //         buf.push_str(&format!(
                                        //             "持有者数量：{}\n\n",
                                        //             data.holders
                                        //         ));
                                        //     }
                                        //     Err(e) => {
                                        //         log::error!("请求价格信息失败 {}", e);
                                        //     }
                                        // }
                                        log::info!("{}", buf.replace("\n\n", "\n"));
                                        notify_webhook(&client, &app_config, &buf).await;
                                    }
                                }
                            }
                        }
                        db_list = airdrops;
                    }
                    Err(e) => {
                        log::error!("反序列化失败 {} ---> {}", e, text);
                        notify_webhook(
                            &client,
                            &app_config,
                            &format!("反序列化 alpha123.uk 数据失败: {}", e),
                        )
                        .await;
                    }
                }
            }
            Err(e) => {
                log::error!("请求数据失败: {}", e);
                notify_webhook(
                    &client,
                    &app_config,
                    &format!("请求 alpha123.uk 数据失败: {}", e),
                )
                .await;
            }
        }
        log::info!("处理耗时：{:?}", start.elapsed());
        log::info!("当前进程 {}", current_pid);
        sys.refresh_all();
        if let Some(process) = sys.process(current_pid) {
            let memory_b = process.memory();
            let virtual_memory_b = process.virtual_memory();

            log::info!(
                "物理内存占用: {} bytes (约 {:.3} MB)",
                memory_b,
                memory_b as f64 / 1024.0 / 1024.0
            );
            log::info!(
                "虚拟内存占用: {} bytes (约 {:.3} MB)",
                virtual_memory_b,
                virtual_memory_b as f64 / 1024.0 / 1024.0
            );
        } else {
            log::error!("无法找到当前进程的信息");
        }
        log::info!("需要等待 {} s 执行下一次请求", sleep_duration);
        sleep(Duration::from_secs(sleep_duration)).await;
    }
}

async fn notify_webhook(client: &Client, config: &AppConfig, msg: &str) {
    if let Some(wecom_arr) = &config.wecom {
        for wecom in wecom_arr {
            if let Err(e) = notify_wecom(&client, &wecom.key, &msg).await {
                log::error!("[wecom]发送通知失败 {}", e);
            }
        }
    }
    if let Some(dingding_arr) = &config.dingding {
        for dingding in dingding_arr {
            if let Err(e) =
                notify_dingding(&client, &dingding.token, dingding.secret.as_deref(), &msg).await
            {
                log::error!("[dingding]发送通知失败 {}", e);
            }
        }
    }
}
