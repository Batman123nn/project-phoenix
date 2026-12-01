use phoenix_api::gateway::GatewayEvent;
use phoenix_model::Id;
use serde_json::Value;

use crate::types::commands_state::{CallRegion, ModalSpec, ParityEvent, sf};
use crate::types::server_settings::ExprOp;


pub fn from_gateway(ev: &GatewayEvent) -> Option<ParityEvent> {
    let (name, data) = match ev {
        GatewayEvent::Unknown { name, data } => (name, data),
        GatewayEvent::PollVoteAddMany(p) => {
            return Some(ParityEvent::PollVotes {
                channel: Id(p.channel_id.0),
                message: Id(p.message_id.0),
                votes: p.votes.iter().map(|v| (v.answer_id, v.users.iter().map(|u| Id(u.0)).collect())).collect(),
            });
        }
        GatewayEvent::ForumUnreads(f) if !f.permission_denied => return Some(ParityEvent::ForumUnreads { forum: Id(f.channel_id.0) }),
        GatewayEvent::GuildEmojisUpdate(e) => {
            let list = e.emojis.iter().filter_map(|x| serde_json::to_value(x).ok()).collect();
            return Some(ParityEvent::Expr { guild: Id(e.guild_id.0), key: "emojis", op: ExprOp::Replace(list) });
        }
        GatewayEvent::SoundboardSoundUpsert(x) => return Some(ParityEvent::Expr { guild: Id(x.guild_id?.0), key: "sounds", op: ExprOp::Upsert(serde_json::to_value(&**x).ok()?) }),
        GatewayEvent::SoundboardSoundDelete(d) => return Some(ParityEvent::Expr { guild: Id(d.guild_id.0), key: "sounds", op: ExprOp::Remove(d.sound_id.0) }),
        _ => return None,
    };
    match name.as_str() {
        "GUILD_STICKERS_UPDATE" => Some(ParityEvent::Expr { guild: sf(data.get("guild_id"))?, key: "stickers", op: ExprOp::Replace(data.get("stickers")?.as_array()?.clone()) }),
        "GUILD_BAN_ADD" | "GUILD_BAN_REMOVE" => Some(ParityEvent::Ban {
            guild: sf(data.get("guild_id"))?,
            user: data.get("user").filter(|u| u.is_object())?.clone(),
            add: name == "GUILD_BAN_ADD",
        }),
        "INTERACTION_MODAL_CREATE" => ModalSpec::from_value(data).map(ParityEvent::Modal),
        "INTERACTION_CREATE" => Some(ParityEvent::InteractionCreate { nonce: sf(data.get("nonce"))?.0, id: sf(data.get("id"))? }),
        "INTERACTION_SUCCESS" => Some(ParityEvent::InteractionSuccess { nonce: sf(data.get("nonce"))?.0, id: sf(data.get("id"))? }),
        "INTERACTION_FAILURE" => Some(ParityEvent::InteractionFailed { nonce: sf(data.get("nonce")).map(|n| n.0) }),
        "APPLICATION_COMMAND_AUTOCOMPLETE_RESPONSE" => Some(ParityEvent::Autocomplete {
            nonce: sf(data.get("nonce"))?.0,
            choices: data
                .get("choices")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|c| (crate::slash::choice_name(c).to_owned(), c.get("value").cloned().unwrap_or(Value::Null)))
                        .collect()
                })
                .unwrap_or_default(),
        }),
        "CALL_CREATE" | "CALL_UPDATE" | "CALL_DELETE" => Some(ParityEvent::Call {
            channel: sf(data.get("channel_id"))?,
            message: if name == "CALL_DELETE" { None } else { sf(data.get("message_id")) },
            ringing: if name == "CALL_DELETE" {
                Vec::new()
            } else {
                data.get("ringing").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| sf(Some(v))).collect()).unwrap_or_default()
            },
            voice: if name == "CALL_DELETE" {
                Some(Vec::new())
            } else {
                data.get("voice_states").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| sf(v.get("user_id"))).collect())
            },
            region: (name != "CALL_DELETE").then(|| CallRegion {
                id: data.get("region").and_then(Value::as_str).map(str::to_owned),
                updated: name == "CALL_UPDATE",
            }),
        }),
        "MESSAGE_POLL_VOTE_ADD" | "MESSAGE_POLL_VOTE_REMOVE" => Some(ParityEvent::PollVote {
            channel: sf(data.get("channel_id"))?,
            message: sf(data.get("message_id"))?,
            user: sf(data.get("user_id"))?,
            answer: data.get("answer_id").and_then(Value::as_u64)? as u32,
            add: name.ends_with("ADD"),
        }),
        "RECENT_MENTION_DELETE" => Some(ParityEvent::RecentMentionDelete(sf(data.get("message_id"))?)),
        _ => None,
    }
}
