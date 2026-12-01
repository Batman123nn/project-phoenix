use phoenix_api::rest::guild_manage::AdminCall;
use phoenix_api::rest::guild_server::ServerCall;
use phoenix_api::rest::stage::StageCall;
use reqwest::Method;

pub use phoenix_api::rest::guard::{GuardedWrite, agent_session, blocked, permitted, read_only, set_writes_enabled, writes_enabled};

use crate::types::actions::ActionRequest;
use crate::types::commands::{ModAction, ParityRequest};

fn moderation_call(c: &AdminCall) -> bool {
    matches!(
        c,
        AdminCall::Kick { .. }
            | AdminCall::Ban { .. }
            | AdminCall::Unban { .. }
            | AdminCall::AddRoleMember { .. }
            | AdminCall::RemoveRoleMember { .. }
            | AdminCall::IncidentActions { .. }
            | AdminCall::Server(ServerCall::DeleteGuild { .. })
    )
}

fn stage_moderation(c: &StageCall) -> bool {
    matches!(
        c,
        StageCall::SetUserSuppress { .. } | StageCall::InviteToSpeak { .. } | StageCall::MoveUserToAudience { .. } | StageCall::End { .. }
    )
}

fn moderation_action(req: &ActionRequest) -> Option<(Method, String)> {
    match req {
        ActionRequest::Admin(c) | ActionRequest::AdminMfa(c, _, _) if moderation_call(c) => {
            let r = phoenix_api::rest::guild_manage::build(c);
            Some((r.method, r.path))
        }
        ActionRequest::SetRole { guild, user, role, add } => {
            Some((if *add { Method::PUT } else { Method::DELETE }, format!("/guilds/{}/members/{}/roles/{}", guild.0, user.0, role.0)))
        }
        ActionRequest::SetMemberRoles { guild, user, .. } => Some((Method::PATCH, format!("/guilds/{}/members/{}", guild.0, user.0))),
        ActionRequest::Stage(c) if stage_moderation(c) => {
            let r = phoenix_api::rest::stage::build(c);
            Some((r.method, r.path))
        }
        _ => None,
    }
}

fn moderation_parity(req: &ParityRequest) -> Option<(Method, String)> {
    let ParityRequest::Moderate { guild, user, action, .. } = req else { return None };
    let (g, u) = (guild.0, user.0);
    Some(match action {
        ModAction::Timeout(_) => (Method::PATCH, format!("/guilds/{g}/members/{u}")),
        ModAction::Kick => (Method::DELETE, format!("/guilds/{g}/members/{u}")),
        ModAction::Ban(_) => (Method::PUT, format!("/guilds/{g}/bans/{u}")),
        ModAction::Unban => (Method::DELETE, format!("/guilds/{g}/bans/{u}")),
    })
}

pub fn refuse_action(allowed: bool, req: &ActionRequest) -> Option<phoenix_api::Error> {
    if allowed {
        return None;
    }
    moderation_action(req).map(|(m, p)| blocked(&m, p))
}

pub fn refuse_parity(allowed: bool, req: &ParityRequest) -> Option<phoenix_api::Error> {
    if allowed {
        return None;
    }
    moderation_parity(req).map(|(m, p)| blocked(&m, p))
}

fn action_method(req: &ActionRequest) -> Option<Method> {
    match req {
        ActionRequest::Admin(c) | ActionRequest::AdminMfa(c, _, _) => Some(phoenix_api::rest::guild_manage::build(c).method),
        ActionRequest::Reminders | ActionRequest::ReportMenu(_) | ActionRequest::Reactors { .. } | ActionRequest::EmojiSource(_) => Some(Method::GET),
        _ => None,
    }
}

pub fn read_only_action(req: &ActionRequest) -> bool {
    matches!(req, ActionRequest::Admin(phoenix_api::rest::guild_manage::AdminCall::MemberSafetySearch { .. })) || action_method(req).is_some_and(|m| read_only(&m))
}

pub fn read_only_write(w: &GuardedWrite) -> bool {
    read_only(&w.method)
}

pub fn read_only_parity(req: &ParityRequest) -> bool {
    matches!(
        req,
        ParityRequest::ForumPosts { .. }
            | ParityRequest::ContentInventory
            | ParityRequest::ScheduledEvents { .. }
            | ParityRequest::Onboarding { .. }
            | ParityRequest::ServerGuide { .. }
            | ParityRequest::FetchThread { .. }
            | ParityRequest::ArchivedThreads { .. }
            | ParityRequest::Mentions { .. }
            | ParityRequest::SavedMessages
            | ParityRequest::ScheduledMessages
            | ParityRequest::RefreshAttachmentUrl(_)
    )
}
