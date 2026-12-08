use std::collections::HashMap;
use std::sync::OnceLock;

use phoenix_model::{Id, Message, ThreadRef};

use crate::history::ChannelMessages;

const MAX_CACHED_CHANNELS: usize = 24;
pub const MAX_BG_CHANNEL_MSGS: usize = 120;
const FULL_HISTORY_CHANNELS: usize = 4;

fn env_usize(name: &str, default: usize, min: usize) -> usize {
    std::env::var(name).ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(default).max(min)
}

fn max_cached_channels() -> usize {
    static V: OnceLock<usize> = OnceLock::new();
    *V.get_or_init(|| env_usize("PHX_HISTORY_CHANNELS", MAX_CACHED_CHANNELS, 2))
}

pub fn max_bg_msgs() -> usize {
    static V: OnceLock<usize> = OnceLock::new();
    *V.get_or_init(|| env_usize("PHX_BG_MSG_CAP", MAX_BG_CHANNEL_MSGS, 20))
}

fn full_history_channels() -> usize {
    static V: OnceLock<usize> = OnceLock::new();
    *V.get_or_init(|| env_usize("PHX_FULL_HISTORY_CHANNELS", FULL_HISTORY_CHANNELS, 1))
}

pub fn trim(messages: &mut HashMap<Id, ChannelMessages>, current: Id, open_thread: Option<Id>) {
    let protected = |k: Id| k == current || Some(k) == open_thread;
    let cap = max_cached_channels();
    while messages.len() > cap {
        let Some(old) = messages
            .iter()
            .filter(|(k, e)| !protected(**k) && !e.loading)
            .min_by_key(|(_, e)| e.last_used)
            .map(|(k, _)| *k)
        else {
            break;
        };
        messages.remove(&old);
    }
    trim_old_histories(messages, protected);
}

fn trim_old_histories(messages: &mut HashMap<Id, ChannelMessages>, protected: impl Fn(Id) -> bool) {
    let mut recent: Vec<u64> = messages.iter().filter(|(k, _)| !protected(**k)).map(|(_, e)| e.last_used).collect();
    let keep_full = full_history_channels();
    if recent.len() <= keep_full {
        return;
    }
    recent.sort_unstable_by_key(|u| std::cmp::Reverse(*u));
    let cutoff = recent[keep_full - 1];
    let bg_cap = max_bg_msgs();
    for (k, e) in messages.iter_mut() {
        let keep = protected(*k) || e.detached || e.loading || e.last_used >= cutoff;
        if keep {
            continue;
        }
        // Pre-rendered markdown costs ~8 KiB per message and is only needed for
        // the channel on screen and a few recent ones. Background/detached
        // channels keep raw messages and rebuild `rendered` when opened again.
        if !e.rendered.is_empty() {
            e.rendered.clear();
            e.rendered.shrink_to_fit();
        }
        if e.msgs.len() > bg_cap {
            let drop_n = e.msgs.len() - bg_cap;
            e.msgs.drain(..drop_n);
            e.reached_start = false;
        }
        e.msgs.shrink_to_fit();
    }
}

pub fn merge_live_tail<T>(page: &mut Vec<T>, live: Vec<T>, id: impl Fn(&T) -> Id) {
    let newest = page.iter().map(|m| id(m).0).max().unwrap_or(0);
    page.extend(live.into_iter().filter(|m| id(m).0 > newest));
}

pub fn attach_thread(msgs: &mut [Message], msg: Id, thread: ThreadRef) -> Option<usize> {
    let ix = msgs.iter().position(|m| m.id == msg)?;
    if msgs[ix].thread.is_none() {
        msgs[ix].thread = Some(thread);
    }
    Some(ix)
}

#[cfg(test)]
mod live_tail_tests {
    use super::*;

    #[test]
    fn keeps_messages_sent_after_the_page_was_requested() {
        let mut page = Vec::<u64>::new();
        merge_live_tail(&mut page, vec![7], |m| Id(*m));
        assert_eq!(page, vec![7]);
    }

    #[test]
    fn drops_live_messages_already_in_the_page() {
        let mut page = vec![3, 5];
        merge_live_tail(&mut page, vec![5, 9], |m| Id(*m));
        assert_eq!(page, vec![3, 5, 9]);
    }

    #[test]
    fn attaches_new_thread_under_its_source_message() {
        let mut msgs = vec![Message { id: Id(1), ..Default::default() }, Message { id: Id(2), ..Default::default() }];
        let ix = attach_thread(&mut msgs, Id(2), ThreadRef { id: Id(2), name: "Plan".into(), message_count: 0 });
        assert_eq!(ix, Some(1));
        assert_eq!(msgs[1].thread.as_ref().map(|t| t.id), Some(Id(2)));
        assert!(msgs[0].thread.is_none());
        assert_eq!(attach_thread(&mut msgs, Id(9), ThreadRef { id: Id(9), name: "x".into(), message_count: 0 }), None);
    }
}
