//! UI-side Chinese labels for the enums that show up in the generic select components.
//!
//! The backend keeps its derived `Display` implementations in English on purpose: the
//! same values feed `log.txt` and the debug panel, where the raw identifiers are
//! wanted. Translation therefore lives here, in one pure-function table per the
//! finalized copy in `docs/localization/screens/README.md`.
//!
//! Every function is total and side-effect free so the select components can take one
//! as an optional `label` callback without changing their default behaviour.

use backend::{
    ActionKeyDirection, ActionKeyWith, CaptureMode, EliteBossBehavior,
    ExchangeHexaBoosterCondition, InputMethod, LinkKeyBinding, PotionMode, RotationMode,
    SwappableFamiliars, WaitAfterBuffered, WebhookProvider,
};

/// `CaptureMode`: Windows screen-capture API names, kept verbatim.
pub fn capture_mode(value: CaptureMode) -> &'static str {
    match value {
        CaptureMode::BitBlt => "BitBlt",
        CaptureMode::WindowsGraphicsCapture => "Windows 10 (1903 and up)",
        CaptureMode::BitBltArea => "BitBltArea",
    }
}

/// `InputMethod`.
pub fn input_method(value: InputMethod) -> &'static str {
    match value {
        InputMethod::Default => "默认",
        InputMethod::Rpc => "RPC",
    }
}

/// `WebhookProvider`: platform proper noun, kept verbatim.
pub fn webhook_provider(value: WebhookProvider) -> &'static str {
    match value {
        WebhookProvider::Discord => "Discord",
    }
}

/// `ActionKeyWith`.
pub fn action_key_with(value: ActionKeyWith) -> &'static str {
    match value {
        ActionKeyWith::Any => "任意",
        ActionKeyWith::Stationary => "静止",
        ActionKeyWith::DoubleJump => "跳跃中",
    }
}

/// `ActionKeyDirection`.
pub fn action_key_direction(value: ActionKeyDirection) -> &'static str {
    match value {
        ActionKeyDirection::Any => "任意",
        ActionKeyDirection::Left => "向左",
        ActionKeyDirection::Right => "向右",
    }
}

/// `WaitAfterBuffered`.
pub fn wait_after_buffered(value: WaitAfterBuffered) -> &'static str {
    match value {
        WaitAfterBuffered::None => "无",
        WaitAfterBuffered::Interruptible => "可中断",
        WaitAfterBuffered::Uninterruptible => "不可中断",
    }
}

/// `RotationMode`.
pub fn rotation_mode(value: RotationMode) -> &'static str {
    match value {
        RotationMode::StartToEnd => "起点到终点",
        RotationMode::StartToEndThenReverse => "起点到终点后折返",
        RotationMode::AutoMobbing => "挂机刷怪",
        RotationMode::PingPong => "往返",
    }
}

/// `EliteBossBehavior`.
pub fn elite_boss_behavior(value: EliteBossBehavior) -> &'static str {
    match value {
        EliteBossBehavior::None => "无",
        EliteBossBehavior::CycleChannel => "循环换频道",
        EliteBossBehavior::UseKey => "使用按键",
    }
}

/// `ExchangeHexaBoosterCondition`.
pub fn exchange_hexa_booster_condition(value: ExchangeHexaBoosterCondition) -> &'static str {
    match value {
        ExchangeHexaBoosterCondition::None => "无",
        ExchangeHexaBoosterCondition::Full => "满",
        ExchangeHexaBoosterCondition::AtLeastOne => "至少一个",
    }
}

/// `SwappableFamiliars`.
pub fn swappable_familiars(value: SwappableFamiliars) -> &'static str {
    match value {
        SwappableFamiliars::All => "全部",
        SwappableFamiliars::Last => "最后一个",
        SwappableFamiliars::SecondAndLast => "倒数第二个",
    }
}

/// `LinkKeyBinding`: the four carrying variants interpolate the bound key.
pub fn link_key_binding(value: LinkKeyBinding) -> String {
    match value {
        LinkKeyBinding::None => "无".to_string(),
        LinkKeyBinding::Before(key) => format!("先按 {key}"),
        LinkKeyBinding::AtTheSame(key) => format!("同时按 {key}"),
        LinkKeyBinding::After(key) => format!("后按 {key}"),
        LinkKeyBinding::Along(key) => format!("按住 {key} 时按"),
    }
}

/// `PotionMode`: the carrying variants interpolate the current `Display` shape.
pub fn potion_mode(value: PotionMode) -> String {
    match value {
        PotionMode::EveryMillis(millis) => format!("每隔({millis})"),
        PotionMode::Percentage(percent) => format!("按百分比({percent})"),
    }
}

#[cfg(test)]
mod tests {
    use backend::{IntoEnumIterator, KeyBinding};

    use super::*;

    #[test]
    fn capture_mode_keeps_the_api_names() {
        assert_eq!(capture_mode(CaptureMode::BitBlt), "BitBlt");
        assert_eq!(
            capture_mode(CaptureMode::WindowsGraphicsCapture),
            "Windows 10 (1903 and up)"
        );
        assert_eq!(capture_mode(CaptureMode::BitBltArea), "BitBltArea");
    }

    #[test]
    fn input_method_is_translated_except_the_acronym() {
        assert_eq!(input_method(InputMethod::Default), "默认");
        assert_eq!(input_method(InputMethod::Rpc), "RPC");
    }

    #[test]
    fn webhook_provider_keeps_the_platform_name() {
        assert_eq!(webhook_provider(WebhookProvider::Discord), "Discord");
    }

    #[test]
    fn action_key_with_is_translated() {
        assert_eq!(action_key_with(ActionKeyWith::Any), "任意");
        assert_eq!(action_key_with(ActionKeyWith::Stationary), "静止");
        assert_eq!(action_key_with(ActionKeyWith::DoubleJump), "跳跃中");
    }

    #[test]
    fn action_key_direction_is_translated() {
        assert_eq!(action_key_direction(ActionKeyDirection::Any), "任意");
        assert_eq!(action_key_direction(ActionKeyDirection::Left), "向左");
        assert_eq!(action_key_direction(ActionKeyDirection::Right), "向右");
    }

    #[test]
    fn wait_after_buffered_is_translated() {
        assert_eq!(wait_after_buffered(WaitAfterBuffered::None), "无");
        assert_eq!(
            wait_after_buffered(WaitAfterBuffered::Interruptible),
            "可中断"
        );
        assert_eq!(
            wait_after_buffered(WaitAfterBuffered::Uninterruptible),
            "不可中断"
        );
    }

    #[test]
    fn rotation_mode_is_translated() {
        assert_eq!(rotation_mode(RotationMode::StartToEnd), "起点到终点");
        assert_eq!(
            rotation_mode(RotationMode::StartToEndThenReverse),
            "起点到终点后折返"
        );
        assert_eq!(rotation_mode(RotationMode::AutoMobbing), "挂机刷怪");
        assert_eq!(rotation_mode(RotationMode::PingPong), "往返");
    }

    #[test]
    fn elite_boss_behavior_is_translated() {
        assert_eq!(elite_boss_behavior(EliteBossBehavior::None), "无");
        assert_eq!(
            elite_boss_behavior(EliteBossBehavior::CycleChannel),
            "循环换频道"
        );
        assert_eq!(elite_boss_behavior(EliteBossBehavior::UseKey), "使用按键");
    }

    #[test]
    fn exchange_hexa_booster_condition_is_translated() {
        assert_eq!(
            exchange_hexa_booster_condition(ExchangeHexaBoosterCondition::None),
            "无"
        );
        assert_eq!(
            exchange_hexa_booster_condition(ExchangeHexaBoosterCondition::Full),
            "满"
        );
        assert_eq!(
            exchange_hexa_booster_condition(ExchangeHexaBoosterCondition::AtLeastOne),
            "至少一个"
        );
    }

    #[test]
    fn swappable_familiars_is_translated() {
        assert_eq!(swappable_familiars(SwappableFamiliars::All), "全部");
        assert_eq!(swappable_familiars(SwappableFamiliars::Last), "最后一个");
        assert_eq!(
            swappable_familiars(SwappableFamiliars::SecondAndLast),
            "倒数第二个"
        );
    }

    #[test]
    fn link_key_binding_keeps_the_none_variant_and_interpolates_the_key() {
        assert_eq!(link_key_binding(LinkKeyBinding::None), "无");
        assert_eq!(
            link_key_binding(LinkKeyBinding::Before(KeyBinding::A)),
            "先按 A"
        );
        assert_eq!(
            link_key_binding(LinkKeyBinding::AtTheSame(KeyBinding::A)),
            "同时按 A"
        );
        assert_eq!(
            link_key_binding(LinkKeyBinding::After(KeyBinding::B)),
            "后按 B"
        );
        assert_eq!(
            link_key_binding(LinkKeyBinding::Along(KeyBinding::A)),
            "按住 A 时按"
        );
    }

    #[test]
    fn potion_mode_interpolates_each_carrying_variant() {
        assert_eq!(potion_mode(PotionMode::EveryMillis(1000)), "每隔(1000)");
        assert_eq!(potion_mode(PotionMode::Percentage(50.0)), "按百分比(50)");
    }

    /// Every enum that appears in a dropdown must have a label for every variant.
    #[test]
    fn every_dropdown_variant_has_a_non_empty_label() {
        for value in CaptureMode::iter() {
            assert!(!capture_mode(value).is_empty());
        }
        for value in InputMethod::iter() {
            assert!(!input_method(value).is_empty());
        }
        for value in WebhookProvider::iter() {
            assert!(!webhook_provider(value).is_empty());
        }
        for value in ActionKeyWith::iter() {
            assert!(!action_key_with(value).is_empty());
        }
        for value in ActionKeyDirection::iter() {
            assert!(!action_key_direction(value).is_empty());
        }
        for value in WaitAfterBuffered::iter() {
            assert!(!wait_after_buffered(value).is_empty());
        }
        for value in RotationMode::iter() {
            assert!(!rotation_mode(value).is_empty());
        }
        for value in EliteBossBehavior::iter() {
            assert!(!elite_boss_behavior(value).is_empty());
        }
        for value in ExchangeHexaBoosterCondition::iter() {
            assert!(!exchange_hexa_booster_condition(value).is_empty());
        }
        for value in SwappableFamiliars::iter() {
            assert!(!swappable_familiars(value).is_empty());
        }
    }
}
