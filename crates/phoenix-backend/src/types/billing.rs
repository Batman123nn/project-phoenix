use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub brand: String,
    pub sub: String,
    pub default: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReceiptIcon {
    Nitro,
    NitroBasic,
    #[default]
    Shop,
    Application,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Payment {
    pub id: String,
    pub date: String,
    pub description: String,
    pub amount: String,
    pub orbs: bool,
    pub icon: ReceiptIcon,
    pub gift: bool,
    pub subtotal: Option<String>,
    pub tax: String,
    pub total: String,
    pub refunded: Option<String>,
    pub source: Option<String>,
    pub refund: Option<Refund>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Refund {
    pub policy: u64,
    pub eligible: bool,
    pub window: Option<(u64, u64)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    pub receipts: Vec<Payment>,
    pub cursor: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Billing {
    pub country: Option<String>,
    pub sources: Vec<Source>,
    pub payments: Vec<Payment>,
    pub cursor: Option<String>,
    pub failed: bool,
}

pub const FIRST_PAGE: u32 = 30;

pub fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned()
}

pub fn parse_sources(v: &Value) -> Vec<Source> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            let ty = p.get("type").and_then(Value::as_u64).unwrap_or(0);
            let (brand, sub) = if ty == 2 {
                ("PayPal".to_owned(), s(p, "email"))
            } else {
                let mut b = s(p, "brand");
                if let Some(f) = b.get(0..1) {
                    b = f.to_uppercase() + &b[1..];
                }
                (b, format!("•••• {}", s(p, "last_4")))
            };
            Source { brand, sub, default: p.get("default").and_then(Value::as_bool).unwrap_or(false) }
        })
        .collect()
}

pub fn source_country(v: &Value, fallback: Option<String>) -> Option<String> {
    let arr = v.as_array()?;
    let pick = arr.iter().find(|p| p.get("default").and_then(Value::as_bool) == Some(true)).or(arr.first());
    pick.and_then(|p| p.get("billing_address")?.get("country")?.as_str().map(str::to_owned)).or(fallback)
}

pub fn mark_default(mut v: Vec<Source>) -> Vec<Source> {
    if v.len() == 1 {
        v[0].default = true;
    }
    v
}

pub fn parse_history(v: &Value) -> History {
    let receipts = v.get("receipts").and_then(Value::as_array).or_else(|| v.as_array()).into_iter().flatten().map(parse_receipt).collect();
    let cursor = v.get("cursor").and_then(Value::as_str).map(str::to_owned);
    History { receipts, cursor }
}

pub fn history_path(before: Option<&str>, limit: u32) -> String {
    match before {
        Some(c) => format!("/users/@me/billing/history?before={c}&limit={limit}"),
        None => format!("/users/@me/billing/history?limit={limit}"),
    }
}
