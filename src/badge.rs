//! 角标口径：一个会话给图标角标加多少。
//!
//! 推送服务端按条累加（[`counts_toward_badge`]），客户端引擎按会话求和（[`badge_weight`]），
//! 两个函数出自同一张表，所以两边算出的数一样：
//!
//! | 会话 | 计入 |
//! | --- | --- |
//! | 已归档 | 不计 |
//! | 免打扰或仅 @我（含 [`ConversationPrefs::with_large_group`] 推出的超大群） | 只计 @我 的消息 |
//! | 其余 | 每条未读 |
//!
//! 业务待处理数（好友申请等）不在这里：它们由调用方另外加到总数上。

use crate::prefs::ConversationPrefs;

/// [`badge_weight`] 的输入：一个会话此刻的未读状态。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BadgeInput {
    /// 会话已归档。
    pub archived: bool,
    /// 接收者对这个会话的偏好（超大群已经并进 `mention_only`）。
    pub prefs: ConversationPrefs,
    /// 未读条数。
    pub unread: u32,
    /// 未读里点名到接收者的条数。
    pub mentions: u32,
}

/// 一条新消息是否给角标加一。`mention` 为点名到接收者（解析不出时按没点名）。
pub const fn counts_toward_badge(archived: bool, prefs: ConversationPrefs, mention: bool) -> bool {
    !archived && (mention || !(prefs.muted || prefs.mention_only))
}

/// 一个会话对角标的贡献：按 [`counts_toward_badge`] 数它的未读，点名的条数不超过未读数。
pub const fn badge_weight(input: &BadgeInput) -> u32 {
    if input.archived {
        0
    } else if input.prefs.muted || input.prefs.mention_only {
        if input.mentions < input.unread {
            input.mentions
        } else {
            input.unread
        }
    } else {
        input.unread
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefs(muted: bool, mention_only: bool) -> ConversationPrefs {
        ConversationPrefs {
            muted,
            mention_only,
        }
    }

    #[test]
    fn the_weight_is_the_count_of_messages_that_count() {
        for archived in [false, true] {
            for (muted, mention_only) in
                [(false, false), (true, false), (false, true), (true, true)]
            {
                for unread in 0..4u32 {
                    for mentions in 0..=unread {
                        let prefs = prefs(muted, mention_only);
                        let counted = (0..unread)
                            .filter(|&i| counts_toward_badge(archived, prefs, i < mentions))
                            .count() as u32;
                        let input = BadgeInput {
                            archived,
                            prefs,
                            unread,
                            mentions,
                        };
                        assert_eq!(badge_weight(&input), counted, "{input:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn mentions_never_exceed_the_unread_count() {
        let input = BadgeInput {
            prefs: prefs(true, false),
            unread: 1,
            mentions: 3,
            ..BadgeInput::default()
        };
        assert_eq!(badge_weight(&input), 1);
    }
}
