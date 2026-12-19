//! 游戏界面语言：启动器显示中文时，新游戏默认也用中文。
//!
//! Minecraft（Java 版与 Horizon 自己的游戏）都把语言存在游戏文件夹的 `options.txt` 里，
//! 键是 `lang`，简体中文是 `zh_cn`。只有文件里还没有这个键时才补上——玩家在游戏里选过别的
//! 语言，那行就是他的选择，启动器不再改。
use crate::i18n::{self, Language};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// `options.txt` 里的语言键。
const KEY: &str = "lang";

/// 简体中文的代码（Minecraft 与 Horizon 自己的语言表都用 `zh_cn`）。
pub const SIMPLIFIED_CHINESE: &str = "zh_cn";

/// 用 `language` 的启动器给游戏的默认语言：中文界面用 `zh_cn`，其他语言让游戏用自己的默认值。
pub fn default_for(language: Language) -> Option<&'static str> {
    (language == Language::Chinese).then_some(SIMPLIFIED_CHINESE)
}

/// `home` 的 `options.txt` 还没有语言设置时，按启动器当前的语言补上；返回是否写了文件。
pub fn ensure(home: &Path) -> Result<bool, String> {
    ensure_in(home, i18n::current())
}

/// [`ensure`]，语言由调用方给（测试不必改全局语言）。
pub fn ensure_in(home: &Path, language: Language) -> Result<bool, String> {
    let Some(code) = default_for(language) else {
        return Ok(false);
    };
    let options = home.join("options.txt");
    let mut text = match fs::read_to_string(&options) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", options.display())),
    };
    if text.lines().any(|line| line.trim_start().starts_with("lang:")) {
        return Ok(false);
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(KEY);
    text.push(':');
    text.push_str(code);
    text.push('\n');
    fs::write(&options, text).map_err(|e| format!("{}: {e}", options.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "horizon-game-language-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_new_game_gets_chinese_before_its_first_start() {
        let dir = home("new");
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(true));
        assert_eq!(
            fs::read_to_string(dir.join("options.txt")).unwrap(),
            "lang:zh_cn\n"
        );
        // 第二次启动不再写。
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(false));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_players_own_settings_and_language_are_kept() {
        let dir = home("kept");
        fs::write(dir.join("options.txt"), "fov:90").unwrap();
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(true));
        assert_eq!(
            fs::read_to_string(dir.join("options.txt")).unwrap(),
            "fov:90\nlang:zh_cn\n"
        );
        fs::write(dir.join("options.txt"), "fov:90\nlang:en_us\n").unwrap();
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(false));
        assert_eq!(
            fs::read_to_string(dir.join("options.txt")).unwrap(),
            "fov:90\nlang:en_us\n"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn another_launcher_language_leaves_the_game_to_its_own_default() {
        let dir = home("english");
        assert_eq!(ensure_in(&dir, Language::English), Ok(false));
        assert!(!dir.join("options.txt").exists());
        assert_eq!(default_for(Language::Chinese), Some("zh_cn"));
        assert_eq!(default_for(Language::Russian), None);
        fs::remove_dir_all(&dir).unwrap();
    }
}
