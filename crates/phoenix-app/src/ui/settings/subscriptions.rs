pub use phoenix_settings_ui::subscriptions::*;
pub use crate::discord_backend::squad::{parse_members};

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn members_owner_first() {
        let u = |id: &str, n: &str| json!({"id": id, "username": n, "discriminator": "0", "avatar": null, "global_name": n});
        let v = json!([
            {"user": u("10", "a"), "member_type": 2},
            {"user": u("11", "b"), "member_type": 1},
            {"user": u("12", "me"), "member_type": 2}
        ]);
        let s = super::parse_members(&v, 12);
        assert_eq!(s.members.len(), 3);
        assert!(s.members[0].owner);
        assert_eq!(s.owner().map(|m| m.user.id.0), Some(11));
        assert!(s.members[2].me);
        assert!(!s.me_owner());
    }
}
