use std::collections::HashMap;
use std::sync::OnceLock;

use parking_lot::RwLock;
use phoenix_model::Id;


pub type RoleGradient = [u32; 3];

fn table() -> &'static RwLock<HashMap<Id, RoleGradient>> {
    static T: OnceLock<RwLock<HashMap<Id, RoleGradient>>> = OnceLock::new();
    T.get_or_init(Default::default)
}

pub fn set(id: Id, primary: u32, secondary: Option<u32>, tertiary: Option<u32>) {
    let secondary = secondary.filter(|&s| s != 0);
    let tertiary = tertiary.filter(|&t| t != 0);
    match secondary {
        Some(s) if primary != 0 => {
            table().write().insert(id, [primary, s, tertiary.unwrap_or(primary)]);
        }
        _ => {
            table().write().remove(&id);
        }
    }
}

pub fn get(id: Id) -> Option<RoleGradient> {
    table().read().get(&id).copied()
}
