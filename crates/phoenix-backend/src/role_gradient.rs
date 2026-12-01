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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_colour_goes_back() {
        set(Id(91), 0x369876, Some(0x71ff9e), None);
        assert_eq!(get(Id(91)), Some([0x369876, 0x71ff9e, 0x369876]));
        set(Id(91), 0x369876, None, None);
        assert_eq!(get(Id(91)), None);
    }

    #[test]
    fn zero_primary_or_secondary_clears_gradient() {
        set(Id(92), 0x112233, Some(0x445566), None);
        assert!(get(Id(92)).is_some());
        set(Id(92), 0, Some(0x445566), None);
        assert_eq!(get(Id(92)), None);
        set(Id(92), 0x112233, Some(0), None);
        assert_eq!(get(Id(92)), None);
    }
}
