//! The interface language. Every string the app shows is written in English at the place that shows it and passed
//! through [`tr!`] (plain text) or [`trf!`] (a template with placeholders); this module answers with the translation
//! for the language in Settings → Display, or the English text itself when there is none.
//!
//! Translations live in `i18n_zh.rs`, one `match` arm per string: a missing arm falls back to English, so a new
//! string never breaks a build and never shows as blank.

use prismocean_model::settings::Language;
use std::sync::atomic::{AtomicU8, Ordering};

/// The language the interface is drawn in (a choice made in Settings, or the system's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    English,
    /// Simplified Chinese (zh-Hans).
    Chinese,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

fn code(lang: Lang) -> u8 {
    match lang {
        Lang::English => 0,
        Lang::Chinese => 1,
    }
}

/// Switch the interface language. Cheap: the next frame's labels ask for it again.
pub fn set(lang: Lang) {
    CURRENT.store(code(lang), Ordering::Relaxed);
}

pub fn current() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == 1 { Lang::Chinese } else { Lang::English }
}

/// The language a setting asks for: the system's when it follows it.
pub fn resolve(language: Language) -> Lang {
    match language {
        Language::System => system_language(),
        Language::English => Lang::English,
        Language::Chinese => Lang::Chinese,
    }
}

/// The interface language this computer is set to, as far as the app cares (Chinese or English).
fn system_language() -> Lang {
    #[cfg(windows)]
    {
        // The user's display language, not the locale: a Chinese Windows asks for Chinese here even with a
        // different regional format. `GetUserDefaultUILanguage` returns a LANGID whose low 10 bits are the primary
        // language: 0x04 is Chinese (any script; the interface only has Simplified).
        let langid = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
        if langid & 0x3ff == 0x04 {
            return Lang::Chinese;
        }
        return Lang::English;
    }
    #[cfg(not(windows))]
    {
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(key) {
                let value = value.to_ascii_lowercase();
                if value.starts_with("zh") {
                    return Lang::Chinese;
                }
            }
        }
        Lang::English
    }
}

/// Translate an interface string written in English.
pub fn t(english: &'static str) -> &'static str {
    match current() {
        Lang::English => english,
        Lang::Chinese => super::i18n_zh::lookup(english).unwrap_or(english),
    }
}

/// Translate a string built at runtime, such as a label that comes from the model layer; text the table doesn't
/// know is given back as it is.
pub fn text(english: &str) -> String {
    match current() {
        Lang::English => english.to_string(),
        Lang::Chinese => super::i18n_zh::lookup(english).unwrap_or(english).to_string(),
    }
}

/// The last line of an error the model raised: the model has no language of its own, so its fixed
/// lead-in is translated here and whatever follows (an OS message, a path) is left as it came.
pub fn error(message: &str) -> String {
    const LEAD: &[(&str, &str)] = &[
        ("Licenses could not be loaded: ", "许可证无法加载："),
        ("License could not be read: ", "许可证无法读取："),
        ("Couldn't open your devices: ", "无法打开设备列表："),
        ("Couldn't read your devices: ", "无法读取设备列表："),
        ("Couldn't rename it: ", "无法重命名："),
        ("Couldn't delete it: ", "无法删除："),
        ("Couldn't save settings: ", "无法保存设置："),
        ("Couldn't save the screenshot: ", "无法保存截图："),
        ("Couldn't save the report: ", "无法保存报告："),
        ("Couldn't record a profile: ", "无法记录性能数据："),
        ("Couldn't update the guest tools: ", "无法更新客户机工具："),
        ("Couldn't add the prepared device: ", "无法添加已准备好的设备："),
        ("Couldn't start firmwarekit: ", "无法启动 firmwarekit："),
        ("Couldn't start the device: ", "无法启动设备："),
        ("Couldn't set up the screen: ", "无法设置画面："),
        ("The guest tools stayed busy: ", "客户机工具一直繁忙："),
        ("App services: ", "应用服务："),
    ];
    match current() {
        Lang::English => message.to_string(),
        Lang::Chinese => {
            for (english, chinese) in LEAD {
                if let Some(rest) = message.strip_prefix(english) {
                    return format!("{chinese}{rest}");
                }
            }
            message.to_string()
        }
    }
}

/// `format!` for a translated template with named placeholders (`{name}`), e.g.
/// `trf!("Stop {name} to switch to this device", name = name)`. Placeholders may move or repeat in a translation.
pub fn format_named(template: &'static str, args: &[(&str, String)]) -> String {
    let mut text = t(template).to_string();
    for (key, value) in args {
        let placeholder = format!("{{{key}}}");
        if text.contains(&placeholder) {
            text = text.replace(&placeholder, value);
        }
    }
    text
}

/// `format!` for a translated template with `{}` placeholders, in order.
pub fn format_positional(template: &'static str, args: &[String]) -> String {
    let text = t(template);
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    let mut args = args.iter();
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        match args.next() {
            Some(value) => out.push_str(value),
            None => {
                out.push_str("{}");
                // No argument left: keep the rest verbatim, placeholders and all.
                return out + &rest[at + 2..];
            }
        }
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

/// The English text in the interface language.
macro_rules! tr {
    ($text:literal) => {
        $crate::ui::i18n::t($text)
    };
}
pub(crate) use tr;

/// A translated template filled in: named placeholders (`trf!("Stop {name}", name = name)`) or positional ones
/// (`trf!("{} ms", value)`).
macro_rules! trf {
    ($template:literal) => {
        $crate::ui::i18n::t($template).to_string()
    };
    ($template:literal, $($key:ident = $value:expr),+ $(,)?) => {
        $crate::ui::i18n::format_named(
            $template,
            &[$((stringify!($key), ::std::string::ToString::to_string(&$value))),+],
        )
    };
    ($template:literal, $($value:expr),+ $(,)?) => {
        $crate::ui::i18n::format_positional(
            $template,
            &[$(::std::string::ToString::to_string(&$value)),+],
        )
    };
}
pub(crate) use trf;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_and_chinese() {
        // One test, not several: the language is a global, and tests run side by side.
        set(Lang::English);
        assert_eq!(t("Settings"), "Settings");
        assert_eq!(trf!("Stop {name}?", name = "iPod"), "Stop iPod?");

        set(Lang::Chinese);
        assert_eq!(t("Settings"), "设置");
        assert_eq!(t("A string no translation has"), "A string no translation has");
        // Chinese puts the name first.
        let text = trf!("Stop {name}?", name = "iPod");
        assert!(text.contains("iPod"), "{text}");
        assert_eq!(error("Couldn't save settings: denied"), "无法保存设置：denied");

        set(Lang::English);
    }

    #[test]
    fn positional_placeholders_fill_in_order() {
        set(Lang::English);
        assert_eq!(format_positional("{} and {}", &["a".into(), "b".into()]), "a and b");
        assert_eq!(format_positional("{} alone", &[]), "{} alone");
    }
}
