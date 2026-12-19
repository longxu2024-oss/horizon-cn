//! 崩溃报告分析：从 crash report 与启动日志里找出最可能的原因和出问题的模组。
//!
//! 参考热门启动器（PCL2、HMCL）的“崩溃分析”：不猜具体代码，只认报告里可靠的标记——Java 的
//! `OutOfMemoryError`、`UnsupportedClassVersionError`，Forge 的缺失前置，Mixin 注入失败，
//! 图形驱动崩溃，以及堆栈与 `Suspected Mods` 段里出现的模组 jar 名。结论只是提示：
//! 玩家按它关掉一个模组试一次，比读整份报告快得多。
use crate::i18n::{tr, trf};

/// 最可能的原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    OutOfMemory,
    JavaVersion,
    MissingDependency,
    Mixin,
    Mods,
    Graphics,
}

/// 一次分析的结论：原因，以及报告里点名的模组文件（最多两个）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnosis {
    pub cause: Cause,
    pub mods: Vec<String>,
}

impl Diagnosis {
    /// 给玩家看的一两行说明，已经按启动器的语言翻译。
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![match self.cause {
            Cause::OutOfMemory => tr(
                "The game ran out of memory. Give this instance more memory in its Edit sheet, then try again.",
            )
            .to_string(),
            Cause::JavaVersion => tr(
                "This Minecraft needs a different Java version. The launcher downloads the right one when the instance follows the version's own Java.",
            )
            .to_string(),
            Cause::MissingDependency => tr(
                "A mod is missing a dependency it needs. Install the missing mod, or remove the mod that asks for it.",
            )
            .to_string(),
            Cause::Mixin => tr(
                "A mod failed to inject (a mixin error), which usually means two mods change the same thing.",
            )
            .to_string(),
            Cause::Mods => tr("The crash points at a mod in this instance.").to_string(),
            Cause::Graphics => tr(
                "The graphics driver stopped the game. Update the graphics driver, or choose another Graphics API in the game's video settings.",
            )
            .to_string(),
        }];
        if !self.mods.is_empty() {
            let mods = self.mods.join(", ");
            out.push(trf(
                "Look at {mods} in this instance's Mods tab: turning it off for one start is the quickest check.",
                &[("mods", mods.as_str())],
            ));
        }
        out
    }
}

/// `report` 与启动日志（`log`）里最可能的原因；报告没有可认的标记时为 `None`。
pub fn diagnose(report: &str, log: &[String]) -> Option<Diagnosis> {
    let mut text = String::from(report);
    for line in log {
        text.push('\n');
        text.push_str(line);
    }
    let lower = text.to_lowercase();
    let mods = mods_in(report);
    let cause = if lower.contains("outofmemoryerror")
        || lower.contains("java heap space")
        || lower.contains("gc overhead limit exceeded")
    {
        Cause::OutOfMemory
    } else if lower.contains("unsupportedclassversionerror")
        || lower.contains("has been compiled by a more recent version of the java runtime")
    {
        Cause::JavaVersion
    } else if lower.contains("missing or unsupported mandatory dependencies")
        || lower.contains("missing dependency")
    {
        Cause::MissingDependency
    } else if lower.contains("mixin apply failed")
        || (lower.contains("org.spongepowered.asm.mixin") && lower.contains("exception"))
    {
        Cause::Mixin
    } else if lower.contains("pixel format not accelerated")
        || lower.contains("the driver does not appear to support opengl")
        || lower.contains("glfw error")
        || lower.contains("exception_access_violation")
    {
        Cause::Graphics
    } else if !mods.is_empty() {
        Cause::Mods
    } else {
        return None;
    };
    Some(Diagnosis { cause, mods })
}

/// 报告里点名的模组 jar：堆栈里的 `mods/xxx.jar`、`xxx.jar%233!/`，Forge 的 `Mod File:` 行，
/// 以及 `Suspected Mods` 段落下的一行一个。加载器和库自己的 jar 不算。
fn mods_in(report: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut suspected = false;
    for line in report.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            suspected = false;
            continue;
        }
        if trimmed.starts_with("--") {
            suspected = trimmed.to_lowercase().contains("suspected mods");
            continue;
        }
        if suspected {
            let name = trimmed.split_once(" (").map_or(trimmed, |(name, _)| name);
            if !name.is_empty() {
                push_once(&mut out, name);
            }
            continue;
        }
        if trimmed.contains(".jar") {
            if let Some(name) = jar_name(trimmed).filter(|name| !is_library(name)) {
                push_once(&mut out, &name);
            }
        }
        if out.len() == 2 {
            break;
        }
    }
    out
}

fn push_once(out: &mut Vec<String>, name: &str) {
    if out.len() < 2 && !out.iter().any(|seen| seen == name) {
        out.push(name.to_string());
    }
}

/// 一行里第一个 `.jar` 的文件名（含 `.jar`）：`…/mods/foo-1.0.jar` 与 `foo.jar%233!/` 都取
/// `foo-1.0.jar`、`foo.jar`。
fn jar_name(line: &str) -> Option<String> {
    let end = line.find(".jar")?;
    let before = &line[..end];
    let start = before
        .rfind(|c: char| {
            matches!(
                c,
                '/' | '\\' | ' ' | '\t' | '[' | '(' | '\'' | '"' | ',' | '='
            )
        })
        .map_or(0, |i| i + 1);
    let name = &before[start..];
    (!name.is_empty()).then(|| format!("{name}.jar"))
}

/// 加载器、Java 运行时和库自己的 jar：它们出现在每条堆栈里，不是崩溃的模组。
fn is_library(name: &str) -> bool {
    const LIBRARIES: &[&str] = &[
        "minecraft",
        "client-extra",
        "client-",
        "intermediary",
        "server-",
        "forge",
        "fabric",
        "quilt",
        "mixinextras",
        "mixin",
        "log4j",
        "authlib",
        "guava",
        "asm",
        "gson",
        "netty",
        "jopt-simple",
        "brigadier",
        "datafixerupper",
        "bootstraplauncher",
        "securejarhandler",
        "jarjar",
        "launchwrapper",
        "commons-",
        "lwjgl",
        "jna",
        "oshi",
        "text2speech",
        "jline",
        "slf4j",
        "opus",
    ];
    let lower = name.to_lowercase();
    LIBRARIES.iter().any(|library| lower.contains(library))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_out_of_memory_is_named_before_any_mod() {
        let report = "Description: Rendering overlay\n\njava.lang.OutOfMemoryError: Java heap space\n";
        let said = diagnose(report, &[]).unwrap();
        assert_eq!(said.cause, Cause::OutOfMemory);
        assert!(said.lines()[0].contains("memory"));
    }

    #[test]
    fn a_too_new_java_and_a_missing_dependency_are_told_apart() {
        let java = "java.lang.UnsupportedClassVersionError: net/minecraft/client/main/Main has been compiled by a more recent version of the Java Runtime (class file version 65.0)";
        assert_eq!(diagnose(java, &[]).unwrap().cause, Cause::JavaVersion);
        let forge = "Missing or unsupported mandatory dependencies:\n\tMod ID: 'patchouli', Requested by: 'examplemod', Actual version: '[MISSING]'";
        assert_eq!(
            diagnose(forge, &[]).unwrap().cause,
            Cause::MissingDependency
        );
    }

    #[test]
    fn a_mixin_failure_and_a_graphics_driver_crash_are_recognised() {
        let mixin = "org.spongepowered.asm.mixin.injection.throwables.InjectionError: Mixin apply failed example.mixins.json:ExampleMixin";
        assert_eq!(diagnose(mixin, &[]).unwrap().cause, Cause::Mixin);
        let driver = "WGL: The driver does not appear to support OpenGL\norg.lwjgl.glfw.GLFWErrorCallback";
        assert_eq!(
            diagnose(driver, &[]).unwrap().cause,
            Cause::Graphics
        );
    }

    #[test]
    fn the_mod_a_stack_names_is_the_one_the_player_is_pointed_at() {
        let report = "java.lang.RuntimeException: boom\n\
            \tat com.example.mod.Example.onInitialize(Example.java:10) ~[examplemod-1.2.jar%233!/:1.2] {re:classloading}\n\
            \tat net.minecraft.client.main.Main.main(Main.java:253) ~[client-intermediary.jar%232!/:?]\n";
        let said = diagnose(report, &[]).unwrap();
        assert_eq!(said.cause, Cause::Mods);
        assert_eq!(said.mods, ["examplemod-1.2.jar"]);
        assert!(said.lines()[1].contains("examplemod-1.2.jar"));
    }

    #[test]
    fn forges_suspected_mods_section_names_the_mod_without_its_jar() {
        let report = "Description: Ticking entity\n\n-- Suspected Mods --\nexamplemod (Example Mod)\n";
        let said = diagnose(report, &[]).unwrap();
        assert_eq!(said.mods, ["examplemod"]);
    }

    #[test]
    fn loader_and_library_jars_are_never_blamed_and_an_ordinary_report_says_nothing() {
        let libraries = "java.lang.RuntimeException: boom\n\
            \tat net.minecraft.client.main.Main.main(Main.java:253) ~[client-intermediary.jar%232!/:?]\n\
            \tat cpw.mods.bootstraplauncher.BootstrapLauncher.main(BootstrapLauncher.java:141) ~[bootstraplauncher-2.0.2.jar:2.0.2]\n";
        assert_eq!(diagnose(libraries, &[]), None);
        assert_eq!(diagnose("Description: Rendering overlay\n", &[]), None);
    }

    #[test]
    fn the_log_can_carry_the_marker_the_report_lacks() {
        let log = [
            "Starting the game".to_string(),
            "java.lang.OutOfMemoryError: Java heap space".to_string(),
        ];
        let said = diagnose("", &log).unwrap();
        assert_eq!(said.cause, Cause::OutOfMemory);
    }
}
