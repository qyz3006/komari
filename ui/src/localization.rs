use backend::{
    DetectionTemplate, Localization, convert_image_to_base64, query_localization, query_template,
    save_capture_image, upsert_localization,
};
use dioxus::{html::FileData, prelude::*};
use futures_util::{StreamExt, future::OptionFuture};

use crate::{
    AppState,
    components::{
        button::{Button, ButtonStyle},
        file::FileInput,
        labeled::Labeled,
        section::Section,
    },
};

#[derive(Debug)]
enum LocalizationUpdate {
    Update(Localization),
}

#[derive(PartialEq, Clone, Copy)]
struct LocalizationContext {
    localization: Memo<Localization>,
    save_localization: Callback<Localization>,
}

#[component]
pub fn LocalizationScreen() -> Element {
    let mut localization = use_context::<AppState>().localization;
    let localization_view = use_memo(move || localization().unwrap_or_default());

    // Handles async operations for localization-related
    let coroutine = use_coroutine(
        move |mut rx: UnboundedReceiver<LocalizationUpdate>| async move {
            while let Some(message) = rx.next().await {
                match message {
                    LocalizationUpdate::Update(new_localization) => {
                        localization.set(Some(upsert_localization(new_localization).await));
                    }
                }
            }
        },
    );
    let save_localization = use_callback(move |new_localization: Localization| {
        coroutine.send(LocalizationUpdate::Update(new_localization));
    });

    use_context_provider(|| LocalizationContext {
        localization: localization_view,
        save_localization,
    });

    use_future(move || async move {
        if localization.peek().is_none() {
            localization.set(Some(query_localization().await));
        }
    });

    rsx! {
        div { class: "flex flex-col h-full overflow-y-auto",
            SectionInfo {}
            SectionPopups {}
            SectionFamiliars {}
            SectionHexa {}
            SectionOthers {}
        }
    }
}

#[component]
fn SectionInfo() -> Element {
    #[component]
    fn Header(title: &'static str) -> Element {
        rsx! {
            th { class: "text-xs text-primary-text text-left font-medium border-b border-primary-border",
                {title}
            }
        }
    }

    #[component]
    fn Data(description: &'static str, #[props(default)] rowspan: Option<usize>) -> Element {
        rsx! {
            td {
                class: "text-xs text-secondary-text border-b border-secondary-border pt-2 pr-1",
                rowspan,
                {description}
            }
        }
    }

    rsx! {
        Section { title: "信息",
            table { class: "table-fixed",
                thead {
                    tr {
                        Header { title: "分区" }
                        Header { title: "功能" }
                        Header { title: "模板" }
                    }
                }
                tbody {
                    tr {
                        Data { description: "弹窗", rowspan: 3 }
                        Data { description: "通过关闭菜单、弹窗、对话框等为角色解卡。" }
                        Data { description: "所有弹窗。" }
                    }
                    tr {
                        Data { description: "回城确认弹窗，并保存怪怪配置。" }
                        Data { description: "确认弹窗。" }
                    }
                    tr {
                        Data { description: "角色死亡时的复活弹窗。" }
                        Data { description: "「确定（新版）」弹窗。" }
                    }
                    tr {
                        Data { description: "怪怪", rowspan: 2 }
                        Data { description: "交换前按等级排序怪怪卡。" }
                        Data { description: "怪怪菜单设置页的「设置等级排序」按钮。" }
                    }
                    tr {
                        Data { description: "交换后保存怪怪配置。" }
                        Data { description: "怪怪菜单设置页的「保存」按钮。" }
                    }
                    tr {
                        Data { description: "HEXA", rowspan: 4 }
                        Data { description: "在 HEXA矩阵中打开索尔艾尔达版本菜单。" }
                        Data { description: "艾尔达变换按钮。" }
                    }
                    tr {
                        Data { description: "打开 HEXA加速器交换菜单。" }
                        Data { description: "HEXA加速器按钮。" }
                    }
                    tr {
                        Data { description: "选择要交换的 HEXA加速器 最大数量。" }
                        Data { description: "最大按钮。" }
                    }
                    tr {
                        Data { description: "索尔艾尔达变换为HEXA加速器。" }
                        Data { description: "变换按钮。" }
                    }
                    tr {
                        Data { description: "其它", rowspan: 4 }
                        Data { description: "检测切换频道菜单是否已打开。" }
                        Data { description: "切换频道文本。" }
                    }
                    tr {
                        Data { description: "检测角色是否进入商城。" }
                        Data { description: "商城文本。" }
                    }
                    tr {
                        Data { description: "检测通用/HEXA加速器是否正在使用。" }
                        Data { description: "计时文本。" }
                    }
                    tr {
                        Data { description: "检测测谎仪事件。" }
                        Data { description: "测谎仪标题。" }
                    }
                }
            }
            div { class: "grid grid-cols-2 gap-3 mt-3",
                Button {
                    style: ButtonStyle::Primary,
                    on_click: move |_| async move {
                        save_capture_image(false).await;
                    },
                    "截取彩色"
                }
                Button {
                    style: ButtonStyle::Primary,
                    on_click: move |_| async move {
                        save_capture_image(true).await;
                    },
                    "截取灰度"
                }
            }
        }
    }
}

#[component]
fn SectionPopups() -> Element {
    let context = use_context::<LocalizationContext>();
    let localization = context.localization;
    let save_localization = context.save_localization;

    rsx! {
        Section { title: "弹窗",
            div { class: "grid grid-cols-2  gap-4",
                LocalizationTemplateInput {
                    label: "确认",
                    template: DetectionTemplate::PopupConfirm,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_confirm_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_confirm_base64,
                }
                LocalizationTemplateInput {
                    label: "是",
                    template: DetectionTemplate::PopupYes,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_yes_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_yes_base64,
                }
                LocalizationTemplateInput {
                    label: "下一步",
                    template: DetectionTemplate::PopupNext,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_next_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_next_base64,
                }
                LocalizationTemplateInput {
                    label: "结束对话",
                    template: DetectionTemplate::PopupEndChat,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_end_chat_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_end_chat_base64,
                }
                LocalizationTemplateInput {
                    label: "确定（新版）",
                    template: DetectionTemplate::PopupOkNew,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_ok_new_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_ok_new_base64,
                }
                LocalizationTemplateInput {
                    label: "确定（旧版）",
                    template: DetectionTemplate::PopupOkOld,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_ok_old_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_ok_old_base64,
                }
                LocalizationTemplateInput {
                    label: "取消（新版）",
                    template: DetectionTemplate::PopupCancelNew,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_cancel_new_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_cancel_new_base64,
                }
                LocalizationTemplateInput {
                    label: "取消（旧版）",
                    template: DetectionTemplate::PopupCancelOld,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            popup_cancel_old_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().popup_cancel_old_base64,
                }
            }
        }
    }
}

#[component]
fn SectionHexa() -> Element {
    let context = use_context::<LocalizationContext>();
    let localization = context.localization;
    let save_localization = context.save_localization;

    rsx! {
        Section { title: "HEXA",
            div { class: "grid grid-cols-2 gap-4",
                LocalizationTemplateInput {
                    label: "艾尔达变换按钮",
                    template: DetectionTemplate::HexaErdaConversionButton,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            hexa_erda_conversion_button_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().hexa_erda_conversion_button_base64,
                }
                LocalizationTemplateInput {
                    label: "HEXA加速器按钮",
                    template: DetectionTemplate::HexaBoosterButton,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            hexa_booster_button_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().hexa_booster_button_base64,
                }
                LocalizationTemplateInput {
                    label: "最大按钮",
                    template: DetectionTemplate::HexaMaxButton,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            hexa_max_button_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().hexa_max_button_base64,
                }
                LocalizationTemplateInput {
                    label: "变换按钮",
                    template: DetectionTemplate::HexaConvertButton,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            hexa_convert_button_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().hexa_convert_button_base64,
                }
            }
        }
    }
}

#[component]
fn SectionFamiliars() -> Element {
    let context = use_context::<LocalizationContext>();
    let localization = context.localization;
    let save_localization = context.save_localization;

    rsx! {
        Section { title: "怪怪",
            div { class: "grid grid-cols-2 gap-4",
                LocalizationTemplateInput {
                    label: "等级排序按钮",
                    template: DetectionTemplate::FamiliarsLevelSort,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            familiar_level_button_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().familiar_level_button_base64,
                }
                LocalizationTemplateInput {
                    label: "保存按钮",
                    template: DetectionTemplate::FamiliarsSaveButton,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            familiar_save_button_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().familiar_save_button_base64,
                }
            }
        }
    }
}

#[component]
fn SectionOthers() -> Element {
    let context = use_context::<LocalizationContext>();
    let localization = context.localization;
    let save_localization = context.save_localization;

    rsx! {
        Section { title: "其它",
            div { class: "grid grid-cols-2 gap-4",
                LocalizationTemplateInput {
                    label: "商城",
                    template: DetectionTemplate::CashShop,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            cash_shop_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().cash_shop_base64,
                }
                LocalizationTemplateInput {
                    label: "切换频道",
                    template: DetectionTemplate::ChangeChannel,
                    tooltip: "此模板为灰度。",
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            change_channel_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().change_channel_base64,
                }
                LocalizationTemplateInput {
                    label: "计时",
                    template: DetectionTemplate::Timer,
                    tooltip: "此模板为灰度。",
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            timer_base64: to_base64(image, true).await,
                            ..localization()
                        });
                    },
                    value: localization().timer_base64,
                }
                LocalizationTemplateInput {
                    label: "测谎仪（新版）",
                    template: DetectionTemplate::LieDetectorNew,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            lie_detector_new_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().lie_detector_new_base64,
                }
                LocalizationTemplateInput {
                    label: "测谎仪（旧版）",
                    template: DetectionTemplate::LieDetectorOld,
                    on_value: move |image: Option<Vec<u8>>| async move {
                        save_localization(Localization {
                            lie_detector_old_base64: to_base64(image, false).await,
                            ..localization()
                        });
                    },
                    value: localization().lie_detector_old_base64,
                }
            }
        }
    }
}

#[component]
fn LocalizationTemplateInput(
    label: &'static str,
    template: DetectionTemplate,
    #[props(default)] tooltip: Option<String>,
    on_value: Callback<Option<Vec<u8>>>,
    value: ReadSignal<Option<String>>,
) -> Element {
    let read_file = use_callback(move |file: FileData| async move {
        on_value(file.read_bytes().await.ok().map(Vec::from));
    });
    let mut base64 = use_signal(String::default);

    use_effect(move || {
        if let Some(value) = value() {
            base64.set(value);
        } else {
            spawn(async move {
                base64.set(query_template(template).await);
            });
        }
    });

    rsx! {
        div { class: "flex gap-2",
            div { class: "flex-grow",
                Labeled { label, tooltip,
                    div { class: "h-6 border-b border-primary-border pb-0.5",
                        img {
                            src: format!("data:image/png;base64,{}", base64()),
                            class: "h-full",
                        }
                    }
                }
            }
            div { class: "flex items-end",
                Button {
                    class: "w-14",
                    style: ButtonStyle::Primary,
                    on_click: move |_| {
                        on_value(None);
                    },

                    "重置"
                }
            }
            div { class: "flex items-end",
                FileInput {
                    on_file: move |file| async move {
                        read_file(file).await;
                    },
                    accept: ".png,image/png",
                    Button { class: "w-14", style: ButtonStyle::Primary, "替换" }
                }
            }
        }
    }
}

async fn to_base64(image: Option<Vec<u8>>, is_grayscale: bool) -> Option<String> {
    OptionFuture::from(image.map(|image| convert_image_to_base64(image, is_grayscale)))
        .await
        .flatten()
}
