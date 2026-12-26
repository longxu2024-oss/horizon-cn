//! 游戏界面语言：启动器显示中文时，游戏也默认中文。
//!
//! Minecraft（Java 版与 Horizon 自己的游戏）都把语言存在游戏文件夹的 `options.txt` 里，
//! 键是 `lang`，简体中文是 `zh_cn`。游戏第一次写 `options.txt` 时用的是 `en_us`，玩家从没在
//! 游戏里选过语言也是这个值——所以只看“有没有这个键”是不够的：启动器自己写下过的语言记在
//! `MARKER` 里，下次启动才知道那一行是不是自己写的。
use crate::i18n::{self, Language};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// `options.txt` 里的语言键。
const KEY: &str = "lang";

/// 启动器上次写进 `options.txt` 的语言。玩家在游戏里改过语言，这一行就和它不同，启动器不再动。
const MARKER: &str = ".horizon-language";

/// 简体中文的代码（Minecraft 与 Horizon 自己的语言表都用 `zh_cn`）。
pub const SIMPLIFIED_CHINESE: &str = "zh_cn";

/// 游戏自己的默认语言（`LanguageManager` 的 `DEFAULT`）。
const GAME_DEFAULT: &str = "en_us";

/// 用 `language` 的启动器给游戏的默认语言：中文界面用 `zh_cn`，其他语言让游戏用自己的默认值。
pub fn default_for(language: Language) -> Option<&'static str> {
    (language == Language::Chinese).then_some(SIMPLIFIED_CHINESE)
}

/// `home` 的 `options.txt` 还没定下语言时，按启动器当前的语言补上；返回是否改了文件。
pub fn ensure(home: &Path) -> Result<bool, String> {
    ensure_in(home, i18n::current())
}

/// [`ensure`]，语言由调用方给（测试不必改全局语言）。
///
/// 只有这三种情况会改：`options.txt` 里没有语言；那一行是启动器上次按自己的语言写的；或者
/// 那一行还是游戏自己的默认英文、而启动器从没给它写过语言（第一次带中文界面启动）。
/// 玩家在游戏里选过的其他语言一直保留。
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
    let marker = home.join(MARKER);
    let written = fs::read_to_string(&marker).ok().map(|m| m.trim().to_owned());
    match current(&text) {
        Some(value) if value == code => {
            // 已经是这个语言，只把标记补上，下次才知道这一行是谁写的。
            write_marker(&marker, code)?;
            Ok(false)
        }
        Some(value) => {
            let ours = written.as_deref() == Some(value.as_str())
                || (written.is_none() && value == GAME_DEFAULT);
            if !ours {
                return Ok(false);
            }
            text = replace(&text, code);
            fs::write(&options, text).map_err(|e| format!("{}: {e}", options.display()))?;
            write_marker(&marker, code)?;
            Ok(true)
        }
        None => {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(KEY);
            text.push(':');
            text.push_str(code);
            text.push('\n');
            fs::write(&options, text).map_err(|e| format!("{}: {e}", options.display()))?;
            write_marker(&marker, code)?;
            Ok(true)
        }
    }
}

/// `options.txt` 里的语言行，没有就是 None。
fn current(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        line.trim_start()
            .strip_prefix(KEY)
            .and_then(|rest| rest.strip_prefix(':'))
            .map(|value| value.trim().to_owned())
    })
}

/// 把 `options.txt` 的语言行换成 `code`，其他行原样保留。
fn replace(text: &str, code: &str) -> String {
    let mut out = String::with_capacity(text.len() + code.len());
    for line in text.lines() {
        if line
            .trim_start()
            .strip_prefix(KEY)
            .and_then(|rest| rest.strip_prefix(':'))
            .is_some()
        {
            out.push_str(KEY);
            out.push(':');
            out.push_str(code);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// 标记只在内容变了时写，免得每次启动都碰一次磁盘。
fn write_marker(marker: &Path, code: &str) -> Result<(), String> {
    if fs::read_to_string(marker).ok().as_deref() == Some(code) {
        return Ok(());
    }
    fs::write(marker, code).map_err(|e| format!("{}: {e}", marker.display()))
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

    fn read(dir: &std::path::Path) -> String {
        fs::read_to_string(dir.join("options.txt")).unwrap_or_default()
    }

    #[test]
    fn a_new_game_gets_chinese_before_its_first_start() {
        let dir = home("new");
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(true));
        assert_eq!(read(&dir), "lang:zh_cn\n");
        // 第二次启动不再写。
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(false));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_players_own_settings_are_kept() {
        let dir = home("kept");
        fs::write(dir.join("options.txt"), "fov:90").unwrap();
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(true));
        assert_eq!(read(&dir), "fov:90\nlang:zh_cn\n");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_language_the_player_picked_in_the_game_is_kept() {
        let dir = home("picked");
        fs::write(dir.join("options.txt"), "fov:90\nlang:fr_fr\n").unwrap();
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(false));
        assert_eq!(read(&dir), "fov:90\nlang:fr_fr\n");
        // 启动器上次自己写的语言仍然由它改：玩家没在游戏里动过。
        fs::write(dir.join("options.txt"), "fov:90\nlang:zh_cn\n").unwrap();
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(false));
        assert_eq!(read(&dir), "fov:90\nlang:zh_cn\n");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_games_default_english_is_taken_over_once() {
        // 游戏自己写的 `lang:en_us`（玩家从没选过语言）：第一次带中文界面启动改成中文。
        let dir = home("default");
        fs::write(dir.join("options.txt"), "renderDistance:8\nlang:en_us\n").unwrap();
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(true));
        assert_eq!(read(&dir), "renderDistance:8\nlang:zh_cn\n");
        // 玩家随后在游戏里改回英文：标记已经记下中文，那一行不是启动器写的，保留。
        fs::write(dir.join("options.txt"), "renderDistance:8\nlang:en_us\n").unwrap();
        assert_eq!(ensure_in(&dir, Language::Chinese), Ok(false));
        assert_eq!(read(&dir), "renderDistance:8\nlang:en_us\n");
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
