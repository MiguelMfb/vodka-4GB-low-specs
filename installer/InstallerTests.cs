// Isolated installer regression fixtures. GPL-3.0-or-later.
using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using System.Web.Script.Serialization;

static class InstallerTests {
    static void Check(bool condition, string message) { if (!condition) throw new Exception("Selftest: " + message); }
    static Dictionary<string, object> Map(object value) { return (Dictionary<string, object>)value; }
    static string Serialize(object value) { return new JavaScriptSerializer().Serialize(value); }
    static Dictionary<string, object> Read(string file) { return new JavaScriptSerializer().Deserialize<Dictionary<string, object>>(File.ReadAllText(file)); }
    internal static void Run() {
        string root = Path.Combine(Path.GetTempPath(), "VODKA-V5-Selftest-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(root);
        // Fixture artifacts are retained in this unique temp root for inspection.
        try {
            string migrationRoot = Path.Combine(root, "migration-selection");
            string selected = Path.Combine(migrationRoot, "VODKA 4GB Low Specs", "MSI-4.1");
            Check(Starter.LegacyDirectory(migrationRoot) == selected, "legacy fallback");
            foreach (string version in new[] { "MSI-V5", "LOW-SPECS-0.9", "LOW-SPECS-0.9-RC2", "LOW-SPECS-0.9-RC3" }) {
                selected = Path.Combine(migrationRoot, "VODKA 4GB Low Specs", version);
                Directory.CreateDirectory(selected);
                // A folder alone must not win over a usable earlier configuration.
                Check(Starter.LegacyDirectory(migrationRoot) != selected, "empty folder ignored");
                File.WriteAllText(Path.Combine(selected, "launcher-config.json"), "{}");
                Check(Starter.LegacyDirectory(migrationRoot) == selected, "newest config wins");
            }
            string old = Path.Combine(root, "MSI-4.1"), fresh = Path.Combine(root, "fresh"), migrated = Path.Combine(root, "migrated");
            Starter.Install(fresh, old);
            string freshConfig = Path.Combine(fresh, "launcher-config.json");
            var cfg = Read(freshConfig);
            Check((string)cfg["language"] == "es", "fresh Spanish");
            Check((string)cfg["activeProfile"] == "MSI V5 - 30 FPS sin FG", "FG OFF default");
            Check(Map(cfg["profiles"]).Count >= 8, "original profiles available");
            string ini = File.ReadAllText(Path.Combine(fresh, "data", "7952987A", "settings.ini"));
            Check(ini.Contains("frame_generation = off") && ini.Contains("frame_rate = 30"), "real frame default");
            File.WriteAllText(freshConfig, "{\"private\":true}");
            Directory.CreateDirectory(Path.Combine(fresh, "cache"));
            File.WriteAllText(Path.Combine(fresh, "cache", "sentinel"), "keep");
            Starter.Install(fresh, old);
            Check(File.ReadAllText(freshConfig) == "{\"private\":true}", "reopen keeps mutable config");
            Check(File.ReadAllText(Path.Combine(fresh, "cache", "sentinel")) == "keep", "reopen keeps cache");
            Directory.CreateDirectory(old);
            Directory.CreateDirectory(Path.Combine(old, "data"));
            File.WriteAllText(Path.Combine(old, "data", "savedata"), "do not move");
            var paths = new Dictionary<string, object> { { "gameDir", "../title" }, { "dataDir", "data" }, { "cacheDir", "../warm-cache" }, { "bindings", "bindings.ini" }, { "modsDir", "mods" }, { "shaderReplace", "shader-replace" } };
            var profile = new Dictionary<string, object> { { "launch", new Dictionary<string, object> { { "mfgUnlocker", "custom/unlocker.dll" } } }, { "settings", new Dictionary<string, object> { { "frame_generation", "2x" } } } };
            var original = new Dictionary<string, object> {
                { "paths", paths }, { "language", "fr" }, { "activeProfile", "Mi perfil" },
                { "launch", new Dictionary<string, object> { { "resolution", "1920x1080" }, { "mfgUnlocker", "custom/unlocker.dll" } } },
                { "profiles", new Dictionary<string, object> { { "Mi perfil", profile }, { "MSI V2 - equilibrado", profile } } }, { "privateSetting", 42 }
            };
            string oldConfig = Path.Combine(old, "launcher-config.json"), originalText = Serialize(original);
            File.WriteAllText(oldConfig, originalText, new UTF8Encoding(true));
            Starter.Install(migrated, old);
            var next = Read(Path.Combine(migrated, "launcher-config.json"));
            var nextPaths = Map(next["paths"]);
            Check((string)next["activeProfile"] == "Mi perfil" && (string)next["language"] == "fr", "active profile and locale preserved");
            Check((int)next["privateSetting"] == 42, "unknown fields preserved");
            Check((string)nextPaths["gameDir"] == Path.GetFullPath(Path.Combine(old, "../title")), "relative game path");
            Check((string)nextPaths["cacheDir"] == Path.GetFullPath(Path.Combine(old, "../warm-cache")), "warm cache path");
            Check((string)nextPaths["dataDir"] == Path.Combine(old, "data"), "old data path");
            Check((string)nextPaths["larpExe"] == Path.Combine(migrated, "vodka.exe"), "new engine");
            Check((string)nextPaths["shaderReplace"] == Path.Combine(migrated, "shader-replace"), "bundled shaders upgraded");
            Check((string)Map(next["launch"])["mfgUnlocker"] == Path.GetFullPath(Path.Combine(old, "custom/unlocker.dll")), "launch DLL path");
            Check((string)Map(Map(Map(next["profiles"])["MSI V2 - equilibrado"])["settings"])["frame_generation"] == "2x", "custom same-name profile preserved");
            Check(File.ReadAllText(oldConfig) == originalText && File.ReadAllText(Path.Combine(old, "data", "savedata")) == "do not move", "old config and data untouched");
            // An explicit custom shader pack is preserved rather than replaced.
            paths["shaderReplace"] = "../custom-pack";
            File.WriteAllText(oldConfig, Serialize(original));
            string custom = Path.Combine(root, "custom");
            Starter.Install(custom, old);
            Check((string)Map(Read(Path.Combine(custom, "launcher-config.json"))["paths"])["shaderReplace"] ==
                Path.GetFullPath(Path.Combine(old, "../custom-pack")), "custom shader pack preserved");
            File.WriteAllText(oldConfig, originalText);
            // Invalid old configuration must not leave a partially installed destination.
            File.WriteAllText(oldConfig, "{invalid");
            string broken = Path.Combine(root, "broken");
            bool invalid = false;
            try { Starter.Install(broken, old); } catch (ArgumentException) { invalid = true; }
            Check(invalid && !Directory.Exists(broken) && File.ReadAllText(oldConfig) == "{invalid", "failed migration is atomic");
            File.WriteAllText(oldConfig, originalText);
            // Existing installations are never repaired destructively.
            string engine = Path.Combine(migrated, "vodka.exe");
            File.AppendAllText(engine, "changed");
            bool refused = false;
            try { Starter.Install(migrated, old); } catch (IOException) { refused = true; }
            Check(refused && File.ReadAllText(oldConfig) == originalText, "changed engine refused");
            bool escape = false;
            try { Starter.PayloadPath(root, "../outside"); } catch (InvalidDataException) { escape = true; }
            Check(escape, "zip traversal rejected");
            File.WriteAllText(Path.Combine(root, "ok.txt"), "Fresh/reopen/migration/profile/cache/corruption/traversal checks passed.");
        } catch (Exception error) { File.WriteAllText(Path.Combine(root, "error.txt"), error.ToString()); throw; }
    }
}
