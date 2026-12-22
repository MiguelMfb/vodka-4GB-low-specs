// VODKA MSI V5 community installer, GPL-3.0-or-later.
// Adapted from MiguelMfb's MSI 4.1 Starter.cs (Source-Installer-MSI-4.1.zip).
// Changed: generated payload manifest, separate installation and non-destructive migration.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Web.Script.Serialization;
using System.Windows.Forms;
[assembly: AssemblyTitle("VODKA LOW SPECS 0.9.1 RC1")]
[assembly: AssemblyVersion("0.9.1.1")]
[assembly: AssemblyDescription("VODKA LOW SPECS 0.9.1 RC1 - 6 GB / 4 GB VRAM specs")]

static class Starter {
    internal static string LegacyDirectory(string root) {
        string legacy = Path.Combine(root, "VODKA 4GB Low Specs", "MSI-4.1");
        foreach (string name in new[] { "MSI-V5", "LOW-SPECS-0.9", "LOW-SPECS-0.9-RC2", "LOW-SPECS-0.9-RC3" }) {
            string candidate = Path.Combine(root, "VODKA 4GB Low Specs", name);
            if (File.Exists(Path.Combine(candidate, "launcher-config.json"))) legacy = candidate;
        }
        return legacy;
    }
    const string DefaultProfile = "MSI V5 - 30 FPS sin FG";
    static readonly UTF8Encoding Utf8 = new UTF8Encoding(false);
    static JavaScriptSerializer Json() { return new JavaScriptSerializer { MaxJsonLength = 16 * 1024 * 1024 }; }
    static string Hash(Stream stream) {
        using (var sha = SHA256.Create()) return BitConverter.ToString(sha.ComputeHash(stream)).Replace("-", "").ToLowerInvariant();
    }
    static string HashFile(string file) { using (var stream = File.OpenRead(file)) return Hash(stream); }
    static Dictionary<string, object> Object(object value) {
        var result = value as Dictionary<string, object>;
        if (result == null) throw new InvalidDataException("La configuración debe contener objetos JSON.");
        return result;
    }
    static Dictionary<string, object> Child(Dictionary<string, object> obj, string key) {
        object value;
        if (!obj.TryGetValue(key, out value)) { value = new Dictionary<string, object>(); obj.Add(key, value); }
        return Object(value);
    }
    static Dictionary<string, object> ReadConfig(string path) {
        return Json().Deserialize<Dictionary<string, object>>(File.ReadAllText(path, Encoding.UTF8));
    }
    internal static string PayloadPath(string root, string name) {
        if (String.IsNullOrEmpty(name) || name.IndexOf(':') >= 0 || name.StartsWith("/") || name.StartsWith("\\"))
            throw new InvalidDataException("Ruta de paquete no válida.");
        string prefix = Path.GetFullPath(root).TrimEnd(Path.DirectorySeparatorChar) + Path.DirectorySeparatorChar;
        string result = Path.GetFullPath(Path.Combine(prefix, name.Replace('/', Path.DirectorySeparatorChar)));
        if (!result.StartsWith(prefix, StringComparison.OrdinalIgnoreCase)) throw new InvalidDataException("Ruta fuera del paquete.");
        return result;
    }
    static void Verify(string destination) {
        foreach (var pair in Manifest.Files) {
            string file = PayloadPath(destination, pair.Key);
            if (!File.Exists(file) || HashFile(file) != pair.Value)
                throw new IOException("Falta o ha cambiado " + pair.Key + ". Se conserva la instalación existente; usa otra carpeta para esta versión.");
        }
    }
    static void Extract(string destination) {
        using (var stream = Assembly.GetExecutingAssembly().GetManifestResourceStream("payload.zip")) {
            if (stream == null || Hash(stream) != Manifest.PayloadSha256) throw new IOException("Descarga incompleta. Descarga de nuevo el instalador.");
            stream.Position = 0;
            var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            using (var archive = new ZipArchive(stream, ZipArchiveMode.Read)) {
                foreach (var entry in archive.Entries) {
                    string path = PayloadPath(destination, entry.FullName);
                    if (entry.Name == "") { Directory.CreateDirectory(path); continue; }
                    string key = entry.FullName.Replace('\\', '/');
                    if (!Manifest.Files.ContainsKey(key) || !seen.Add(path)) throw new InvalidDataException("Contenido de paquete inesperado o duplicado.");
                    Directory.CreateDirectory(Path.GetDirectoryName(path));
                    using (var from = entry.Open()) using (var to = File.Open(path, FileMode.CreateNew, FileAccess.Write)) from.CopyTo(to);
                }
            }
        }
        Verify(destination);
    }
    static void ResolvePath(Dictionary<string, object> obj, string key, string basis, string fallback) {
        object raw;
        string path = obj.TryGetValue(key, out raw) ? raw as string : null;
        if (raw != null && path == null) throw new InvalidDataException("Ruta no válida: " + key);
        if (String.IsNullOrWhiteSpace(path)) path = fallback;
        if (!String.IsNullOrEmpty(path)) obj[key] = Path.GetFullPath(Path.IsPathRooted(path) ? path : Path.Combine(basis, path));
    }
    static void ResolveLaunch(Dictionary<string, object> obj, string basis) {
        object launch;
        if (obj.TryGetValue("launch", out launch)) ResolvePath(Object(launch), "mfgUnlocker", basis, null);
    }
    internal static Dictionary<string, object> MakeConfig(string extracted, string destination, string legacy) {
        var profiles = new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);
        foreach (string file in Directory.GetFiles(Path.Combine(extracted, "profiles"), "*.json")) {
            var profile = ReadConfig(file);
            object raw;
            if (!profile.TryGetValue("name", out raw) || !(raw is string)) throw new InvalidDataException("Perfil sin nombre.");
            string name = (string)raw;
            profile.Remove("name");
            if (profiles.ContainsKey(name)) throw new InvalidDataException("Nombre de perfil duplicado.");
            profiles.Add(name, profile);
        }
        if (profiles.Count < 8 || !profiles.ContainsKey(DefaultProfile)) throw new InvalidDataException("Faltan los perfiles de VODKA LOW SPECS 0.9.");
        string oldConfig = Path.Combine(legacy, "launcher-config.json");
        Dictionary<string, object> config;
        if (File.Exists(oldConfig)) {
            config = ReadConfig(oldConfig);
            var paths = Child(config, "paths");
            foreach (string key in new[] { "gameDir", "bindings", "shaderReplace", "modsDir" }) ResolvePath(paths, key, legacy, null);
            ResolvePath(paths, "dataDir", legacy, "data");
            ResolvePath(paths, "cacheDir", legacy, "cache");
            // A bundled RC4 replacement pack must follow the new runtime.
            // Explicit custom packs outside the legacy bundle remain selected.
            object shader;
            if (paths.TryGetValue("shaderReplace", out shader) && shader is string &&
                String.Equals(((string)shader).TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar),
                    Path.Combine(Path.GetFullPath(legacy), "shader-replace"), StringComparison.OrdinalIgnoreCase))
                paths["shaderReplace"] = Path.Combine(destination, "shader-replace");
            ResolveLaunch(config, legacy);
            foreach (var entry in Child(config, "profiles")) ResolveLaunch(Object(entry.Value), legacy);
        } else {
            config = new Dictionary<string, object>();
            config["paths"] = new Dictionary<string, object> {
                { "gameDir", "" }, { "dataDir", Path.Combine(destination, "data") }, { "cacheDir", Path.Combine(destination, "cache") }
            };
            config["profiles"] = new Dictionary<string, object>();
            config["activeProfile"] = DefaultProfile;
            config["launch"] = Object(profiles[DefaultProfile])["launch"];
            var launch = Child(config, "launch");
            launch["autoRuntimes"] = true;
            launch["gameLanguage"] = "es-MX";
            launch["disableNativeMods"] = true;
            config["language"] = "es";
            config["rainFixDefaultV090"] = true;
            config["rememberWindowState"] = true;
            config["theme"] = new Dictionary<string, object> { { "preset", "ember" }, { "colors", new Dictionary<string, object>() } };
            WriteSettings(extracted, Object(Object(profiles[DefaultProfile])["settings"]));
        }
        Child(config, "paths")["larpExe"] = Path.Combine(destination, "vodka.exe");
        var saved = Child(config, "profiles");
        var names = new HashSet<string>(saved.Keys, StringComparer.OrdinalIgnoreCase);
        object active;
        if (config.TryGetValue("activeProfile", out active) && active is string) names.Add((string)active);
        foreach (var pair in profiles) if (names.Add(pair.Key)) saved.Add(pair.Key, pair.Value);
        return config;
    }
    static void WriteSettings(string extracted, Dictionary<string, object> values) {
        // INI sections follow the upstream portable MSI profile format.
        var text = new StringBuilder("[picture]\r\n");
        foreach (var pair in values) {
            if (pair.Key == "directional_shadow_quality") text.Append("\r\n[untested]\r\n");
            if (pair.Key.IndexOfAny(new[] { '\r', '\n', '=' }) >= 0 || Convert.ToString(pair.Value).IndexOfAny(new[] { '\r', '\n' }) >= 0)
                throw new InvalidDataException("Valor de perfil no válido.");
            text.Append(pair.Key).Append(" = ").Append(pair.Value).Append("\r\n");
        }
        string path = Path.Combine(extracted, "data", "7952987A", "settings.ini");
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        File.WriteAllText(path, text.ToString(), Utf8);
    }
    internal static void Install(string destination, string legacy) {
        destination = Path.GetFullPath(destination);
        if (Directory.Exists(destination)) { Verify(destination); return; }
        string staging = destination + ".install-" + Guid.NewGuid().ToString("N");
        Directory.CreateDirectory(staging);
        try {
            Extract(staging);
            var config = MakeConfig(staging, destination, legacy);
            File.WriteAllText(Path.Combine(staging, "launcher-config.json"), Json().Serialize(config), Utf8);
            Directory.Move(staging, destination);
        } finally {
            // Only this invocation's random staging sibling is ever removed.
            if (Directory.Exists(staging)) Directory.Delete(staging, true);
        }
    }
    [STAThread] static int Main(string[] args) {
        bool verify = false, selftest = false;
        string testDirectory = null, migrateFrom = null;
        int waitForPid = 0;
        try {
            for (int i = 0; i < args.Length; ++i) {
                if (args[i] == "--verificar") verify = true;
                else if (args[i] == "--selftest") { selftest = true; verify = true; }
                else if (args[i] == "--directorio" && i + 1 < args.Length) testDirectory = Path.GetFullPath(args[++i]);
                else if (args[i] == "--migrate-from" && i + 1 < args.Length) migrateFrom = Path.GetFullPath(args[++i]);
                else if (args[i] == "--wait-for-pid" && i + 1 < args.Length) {
                    if (!Int32.TryParse(args[++i], out waitForPid) || waitForPid <= 0) throw new ArgumentException("PID de actualización inválido.");
                }
                else throw new ArgumentException("Argumento no reconocido.");
            }
            if (testDirectory != null && !verify) throw new ArgumentException("--directorio requiere --verificar; nunca inicia el lanzador.");
            if (selftest) { InstallerTests.Run(); return 0; }
            string root = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            if (String.IsNullOrWhiteSpace(root)) throw new IOException("Falta LocalAppData.");
            string legacy = LegacyDirectory(root);
            if (migrateFrom != null && !verify) {
                if (!File.Exists(Path.Combine(migrateFrom, "launcher-config.json"))) throw new IOException("No se encuentra la configuración de origen.");
                legacy = migrateFrom;
            }
            string destination = Path.Combine(root, "VODKA 4GB Low Specs", "LOW-SPECS-0.9.1-RC1");
            if (verify) {
                destination = testDirectory ?? Path.Combine(Path.GetTempPath(), "VODKA-V5-Check-" + Guid.NewGuid().ToString("N"));
                if (Directory.Exists(destination) || File.Exists(destination)) throw new IOException("La carpeta de prueba debe ser nueva.");
                // Verification must not read a player's real configuration.
                legacy = destination + ".no-legacy";
            }
            Install(destination, legacy);
            if (verify) {
                Install(destination, legacy);
                File.WriteAllText(destination + ".ok.txt", "VODKA LOW SPECS 0.9.1 RC1: extracción y reapertura verificadas.", Utf8);
                return 0;
            }
            if (waitForPid > 0) {
                Process previousProcess = null;
                try { previousProcess = Process.GetProcessById(waitForPid); }
                catch (ArgumentException) { }
                if (previousProcess != null) {
                    using (previousProcess) {
                        if (!previousProcess.WaitForExit(30000)) throw new IOException("Cierra el lanzador anterior y vuelve a abrir esta actualización.");
                    }
                }
            }
            Process.Start(new ProcessStartInfo(Path.Combine(destination, "vodka-launcher.exe")) { WorkingDirectory = destination, UseShellExecute = false });
            return 0;
        } catch (Exception error) {
            if (!verify) MessageBox.Show(error.Message, "VODKA LOW SPECS 0.9.1 RC1", MessageBoxButtons.OK, MessageBoxIcon.Error);
            else Console.Error.WriteLine(error.ToString());
            return 1;
        }
    }
}
