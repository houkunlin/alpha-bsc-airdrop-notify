#[cfg(test)]
use chrono::Local;
#[cfg(test)]
use crate::alpha::{AirdropItem, NumberOrString};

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
