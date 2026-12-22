//! Optional LOW SPECS bootstrap updates. The legacy ZIP/upstream updater stays disabled.
//! A fresh side-by-side installation preserves the old bootstrap's immutable manifest.
use super::*;

const REPOSITORY: &str = "MiguelMfb/vodka-4GB-low-specs";
const API: &str =
    "https://api.github.com/repos/MiguelMfb/vodka-4GB-low-specs/releases?per_page=100";
const MIN_VERSION: ForkVersion = ForkVersion {
    major: 0,
    minor: 9,
    patch: 1,
    rc: Some(1),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ForkVersion {
    major: u32,
    minor: u32,
    patch: u32,
    rc: Option<u32>,
}

impl Ord for ForkVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.rc, other.rc) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(&b),
            })
    }
}

impl PartialOrd for ForkVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn parse_canonical_u32(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if text.len() > 1 && text.starts_with('0') {
        return None;
    }
    text.parse().ok()
}

fn parse_triple(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.split('.');
    let major = parse_canonical_u32(parts.next()?)?;
    let minor = parse_canonical_u32(parts.next()?)?;
    let patch = parse_canonical_u32(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

impl ForkVersion {
    fn parse_tag(tag: &str) -> Option<Self> {
        let rest = tag.strip_prefix('v')?;
        let (core, rc) = if let Some((base, suffix)) = rest.split_once("-low-specs-rc.") {
            let n = parse_canonical_u32(suffix)?;
            if n == 0 {
                return None;
            }
            (base, Some(n))
        } else if let Some(base) = rest.strip_suffix("-low-specs") {
            (base, None)
        } else {
            return None;
        };
        let (major, minor, patch) = parse_triple(core)?;
        let version = Self {
            major,
            minor,
            patch,
            rc,
        };
        (version >= MIN_VERSION).then_some(version)
    }

    fn parse_cargo(version: &str) -> Option<Self> {
        let (core, rc) = if let Some((base, suffix)) = version.split_once("-rc.") {
            let n = parse_canonical_u32(suffix)?;
            if n == 0 {
                return None;
            }
            (base, Some(n))
        } else {
            (version, None)
        };
        let (major, minor, patch) = parse_triple(core)?;
        let parsed = Self {
            major,
            minor,
            patch,
            rc,
        };
        (parsed >= MIN_VERSION).then_some(parsed)
    }

    fn parse_requested(value: &str) -> Option<Self> {
        if let Some(tag) = Self::parse_tag(value) {
            return Some(tag);
        }
        let (core, rc) = if let Some((base, suffix)) = value.split_once(" RC") {
            let n = parse_canonical_u32(suffix)?;
            if n == 0 {
                return None;
            }
            (base, Some(n))
        } else {
            (value, None)
        };
        let (major, minor, patch) = parse_triple(core)?;
        let parsed = Self {
            major,
            minor,
            patch,
            rc,
        };
        (parsed >= MIN_VERSION).then_some(parsed)
    }

    fn tag(self) -> String {
        match self.rc {
            Some(rc) => format!("v{}.{}.{}-low-specs-rc.{rc}", self.major, self.minor, self.patch),
            None => format!("v{}.{}.{}-low-specs", self.major, self.minor, self.patch),
        }
    }

    fn display(self) -> String {
        match self.rc {
            Some(rc) => format!("{}.{}.{} RC{rc}", self.major, self.minor, self.patch),
            None => format!("{}.{}.{}", self.major, self.minor, self.patch),
        }
    }

    fn exe_name(self) -> String {
        match self.rc {
            Some(rc) => format!("VODKA-LOW-SPECS-{}.{}.{}-RC{rc}.exe", self.major, self.minor, self.patch),
            None => format!("VODKA-LOW-SPECS-{}.{}.{}.exe", self.major, self.minor, self.patch),
        }
    }

    fn sums_name(self) -> String {
        match self.rc {
            Some(rc) => format!("SHA256SUMS-{}.{}.{}-RC{rc}.txt", self.major, self.minor, self.patch),
            None => format!("SHA256SUMS-{}.{}.{}.txt", self.major, self.minor, self.patch),
        }
    }
}

fn installed_version() -> Option<ForkVersion> {
    ForkVersion::parse_cargo(CURRENT_VERSION)
}

fn response_host(url: &Url) -> bool {
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return false;
    }
    match url.host_str() {
        Some("api.github.com") => url.path() == format!("/repos/{REPOSITORY}/releases"),
        Some("github.com") => url
            .path()
            .starts_with(&format!("/{REPOSITORY}/releases/download/")),
        Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com") => true,
        _ => false,
    }
}

fn client() -> Result<Client> {
    Ok(Client::builder()
        .https_only(true)
        .referer(false)
        .user_agent(format!("VODKA-LOW-SPECS/{CURRENT_VERSION}"))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() <= 5 && response_host(attempt.url()) {
                attempt.follow()
            } else {
                attempt.error("Refusing non-LOW-SPECS update redirect")
            }
        }))
        .build()?)
}

fn select_for(
    current: ForkVersion,
    releases: Vec<GitHubRelease>,
    requested: Option<ForkVersion>,
) -> Result<UpdateInfo> {
    let mut candidates = Vec::new();
    for release in releases {
        let Some(version) = ForkVersion::parse_tag(&release.tag_name) else {
            continue;
        };
        if release.draft || requested.is_some_and(|want| want != version) {
            continue;
        }
        let page = format!("https://github.com/{REPOSITORY}/releases");
        let tag = &release.tag_name;
        ensure!(
            release.html_url == format!("{page}/tag/{tag}"),
            "Unexpected LOW SPECS release page"
        );
        let asset_name = version.exe_name();
        let sums_name = version.sums_name();
        let asset = |name: &str| -> Result<&GitHubAsset> {
            let files: Vec<_> = release.assets.iter().filter(|a| a.name == name).collect();
            ensure!(
                files.len() == 1,
                "LOW SPECS release missing or duplicating {name}"
            );
            let file = files[0];
            ensure!(
                file.browser_download_url == format!("{page}/download/{tag}/{name}"),
                "Unexpected LOW SPECS asset URL"
            );
            Ok(file)
        };
        let exe = asset(&asset_name)?;
        let sums = asset(&sums_name)?;
        ensure!(
            (1..=MAX_RELEASE_ZIP).contains(&exe.size) && (1..=65536).contains(&sums.size),
            "Invalid LOW SPECS asset size"
        );
        candidates.push((
            version,
            UpdateInfo {
                current_version: current.display(),
                latest_version: version.display(),
                update_available: version > current,
                release_name: release
                    .name
                    .clone()
                    .unwrap_or_else(|| format!("VODKA LOW SPECS {}", version.display())),
                release_url: release.html_url.clone(),
                notes: release.body.clone().unwrap_or_default(),
                asset_url: Some(exe.browser_download_url.clone()),
                asset_size: Some(exe.size),
                checksums_url: Some(sums.browser_download_url.clone()),
                source: REPOSITORY.to_owned(),
            },
        ));
    }
    candidates
        .into_iter()
        .max_by_key(|(version, _)| *version)
        .map(|(_, info)| info)
        .context("No hay una actualización LOW SPECS compatible publicada")
}

fn fetch(requested: Option<&str>) -> Result<UpdateInfo> {
    let current =
        installed_version().context("Esta versión de LOW SPECS necesita actualización manual")?;
    let requested = requested
        .map(|value| ForkVersion::parse_requested(value).context("Invalid LOW SPECS version"))
        .transpose()?;
    let response = client()?
        .get(API)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()?
        .error_for_status()?;
    ensure!(
        response_host(response.url()),
        "Unexpected LOW SPECS metadata host"
    );
    let mut text = String::new();
    response
        .take(8 * 1024 * 1024 + 1)
        .read_to_string(&mut text)?;
    ensure!(
        text.len() <= 8 * 1024 * 1024,
        "Release metadata exceeds size limit"
    );
    select_for(current, serde_json::from_str(&text)?, requested)
}

pub fn check() -> Result<UpdateInfo> {
    fetch(None)
}

fn checksum(text: &str, name: &str) -> Result<String> {
    let mut matches = Vec::new();
    for line in text.lines() {
        let Some((hash, file)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        if file.trim().trim_start_matches('*') == name {
            ensure!(
                hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
                "Invalid bootstrap SHA-256"
            );
            matches.push(hash.to_ascii_lowercase());
        }
    }
    ensure!(matches.len() == 1, "Missing or ambiguous bootstrap SHA-256");
    Ok(matches.remove(0))
}

pub fn install_and_restart(
    app: &AppHandle,
    base: &Path,
    requested: Option<&str>,
) -> Result<UpdateInfo> {
    ensure!(cfg!(windows), "LOW SPECS in-app updates require Windows");
    let target = requested.context("Choose the LOW SPECS version to install")?;
    let info = fetch(Some(target))?;
    ensure!(
        info.update_available,
        "LOW SPECS is already current; automatic downgrades are disabled"
    );
    let version = ForkVersion::parse_requested(&info.latest_version)
        .context("Invalid LOW SPECS release")?;
    let name = version.exe_name();
    let base = base
        .canonicalize()
        .context("Locating current LOW SPECS configuration")?;
    ensure!(
        base.join("launcher-config.json").is_file(),
        "Current launcher configuration not found"
    );
    let cache =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is unavailable")?)
            .join("VODKA 4GB Low Specs")
            .join("updates");
    fs::create_dir_all(&cache)?;
    let http = client()?;
    emit_progress(
        app,
        "checking",
        "Verificando actualización LOW SPECS…",
        0,
        info.asset_size,
    );
    let response = http
        .get(info.checksums_url.as_ref().context("Missing checksums")?)
        .send()?
        .error_for_status()?;
    ensure!(response_host(response.url()), "Unexpected checksum host");
    let mut sums = String::new();
    response.take(65537).read_to_string(&mut sums)?;
    ensure!(sums.len() <= 65536, "Checksum manifest too large");
    let expected = checksum(&sums, &name)?;
    let mut response = http
        .get(info.asset_url.as_ref().context("Missing bootstrap")?)
        .send()?
        .error_for_status()?;
    ensure!(response_host(response.url()), "Unexpected bootstrap host");
    let mut temp = tempfile::Builder::new()
        .prefix("low-specs-")
        .suffix(".exe")
        .tempfile_in(&cache)?;
    let mut hash = Sha256::new();
    let mut count = 0u64;
    let mut buffer = [0u8; 65536];
    let mut last = Instant::now();
    loop {
        let n = response.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        count += n as u64;
        ensure!(count <= MAX_RELEASE_ZIP, "Bootstrap exceeds size limit");
        hash.update(&buffer[..n]);
        temp.write_all(&buffer[..n])?;
        if last.elapsed() >= Duration::from_millis(150) {
            emit_progress(
                app,
                "downloading",
                "Descargando LOW SPECS…",
                count,
                info.asset_size,
            );
            last = Instant::now();
        }
    }
    ensure!(
        Some(count) == info.asset_size,
        "Bootstrap size differs from release metadata"
    );
    verify_checksum(hash, &expected)?;
    temp.flush()?;
    temp.as_file().sync_all()?;
    let (_, path) = temp
        .keep()
        .context("Keeping verified LOW SPECS bootstrap")?;
    emit_progress(
        app,
        "restarting",
        "Instalando LOW SPECS en una carpeta nueva…",
        count,
        info.asset_size,
    );
    let launch = crate::platform::command(&path)
        .arg("--migrate-from")
        .arg(&base)
        .arg("--wait-for-pid")
        .arg(std::process::id().to_string())
        .spawn();
    if let Err(error) = launch {
        let _ = fs::remove_file(path);
        return Err(error.into());
    }
    app.exit(0);
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ver(major: u32, minor: u32, patch: u32, rc: Option<u32>) -> ForkVersion {
        ForkVersion {
            major,
            minor,
            patch,
            rc,
        }
    }

    fn fixture(version: ForkVersion) -> GitHubRelease {
        let tag = version.tag();
        let page = format!("https://github.com/{REPOSITORY}/releases");
        GitHubRelease {
            tag_name: tag.clone(),
            draft: false,
            prerelease: version.rc.is_some(),
            name: None,
            body: None,
            html_url: format!("{page}/tag/{tag}"),
            assets: [version.exe_name(), version.sums_name()]
                .into_iter()
                .map(|name| GitHubAsset {
                    browser_download_url: format!("{page}/download/{tag}/{name}"),
                    name,
                    size: 100,
                })
                .collect(),
        }
    }

    #[test]
    fn metadata_selection_orders_rc_and_stable_and_blocks_cross_repo_assets() {
        let rc1 = ver(0, 9, 1, Some(1));
        let rc2 = ver(0, 9, 1, Some(2));
        let rc12 = ver(0, 9, 1, Some(12));
        let stable = ver(0, 9, 1, None);
        let next_rc = ver(0, 9, 2, Some(1));

        let selected = select_for(rc1, vec![fixture(rc1), fixture(rc12), fixture(rc2)], None).unwrap();
        assert_eq!(selected.latest_version, "0.9.1 RC12");
        assert!(selected.update_available);

        let to_stable = select_for(rc12, vec![fixture(rc12), fixture(stable)], None).unwrap();
        assert_eq!(to_stable.latest_version, "0.9.1");
        assert!(to_stable.update_available);

        let to_next = select_for(stable, vec![fixture(stable), fixture(next_rc)], None).unwrap();
        assert_eq!(to_next.latest_version, "0.9.2 RC1");
        assert!(to_next.update_available);

        let current_only = select_for(rc1, vec![fixture(rc1)], None).unwrap();
        assert!(!current_only.update_available);
        assert_eq!(current_only.current_version, "0.9.1 RC1");

        assert_eq!(
            select_for(rc1, vec![fixture(rc1), fixture(rc2)], Some(rc2))
                .unwrap()
                .latest_version,
            "0.9.1 RC2"
        );
        assert!(select_for(rc1, vec![fixture(rc1)], Some(rc2)).is_err());

        let mut wrong = fixture(rc2);
        wrong.assets[0].browser_download_url =
            "https://github.com/skuza-oss/vodka/releases/download/v0.9.0/vodka-win64.zip".into();
        assert!(select_for(rc1, vec![wrong], None).is_err());

        let mut duplicate = fixture(rc2);
        duplicate.assets.push(GitHubAsset {
            name: duplicate.assets[0].name.clone(),
            browser_download_url: duplicate.assets[0].browser_download_url.clone(),
            size: 100,
        });
        assert!(select_for(rc1, vec![duplicate], None).is_err());

        let mut hidden = fixture(ver(0, 9, 9, None));
        hidden.draft = true;
        assert!(select_for(rc1, vec![hidden], None).is_err());

        let mut wrong_page = fixture(rc2);
        wrong_page.html_url = "https://github.com/skuza-oss/vodka/releases/tag/v0.9.0".into();
        assert!(select_for(rc1, vec![wrong_page], None).is_err());

        let mut missing = fixture(rc2);
        missing.assets.pop();
        assert!(select_for(rc1, vec![missing], None).is_err());

        let mut oversized = fixture(rc2);
        oversized.assets[0].size = MAX_RELEASE_ZIP + 1;
        assert!(select_for(rc1, vec![oversized], None).is_err());

        let mut no_size = fixture(rc2);
        no_size.assets[0].size = 0;
        assert!(select_for(rc1, vec![no_size], None).is_err());
    }

    #[test]
    fn tags_and_versions_accept_only_canonical_low_specs_contract() {
        assert_eq!(
            ForkVersion::parse_tag("v0.9.1-low-specs-rc.1"),
            Some(ver(0, 9, 1, Some(1)))
        );
        assert_eq!(
            ForkVersion::parse_tag("v0.9.1-low-specs"),
            Some(ver(0, 9, 1, None))
        );
        assert_eq!(
            ForkVersion::parse_tag("v0.9.2-low-specs-rc.10"),
            Some(ver(0, 9, 2, Some(10)))
        );
        assert_eq!(
            ForkVersion::parse_requested("0.9.1 RC2"),
            Some(ver(0, 9, 1, Some(2)))
        );
        assert_eq!(
            ForkVersion::parse_requested("0.9.1"),
            Some(ver(0, 9, 1, None))
        );
        assert_eq!(installed_version(), Some(ver(0, 9, 1, Some(1))));
        for bad in [
            "v0.9-low-specs-rc.2",
            "v0.9-low-specs-rc.3",
            "v0.9-low-specs-ui.1",
            "v0.9.0-low-specs",
            "v0.9.0-low-specs-rc.1",
            "v0.9.1-low-specs-rc.0",
            "v0.9.1-low-specs-rc.01",
            "v0.9.1",
            "v5.0.0-rc.3",
            "v4.1-msi",
            "v0.9.1-low-specs-rc.1/evil",
        ] {
            assert_eq!(ForkVersion::parse_tag(bad), None, "{bad}");
        }
    }

    #[test]
    fn hosts_are_own_repository_only_no_mirror_or_upstream() {
        for bad in [
            "https://api.github.com/repos/skuza-oss/vodka/releases",
            "https://github.com/skuza-oss/vodka/releases/download/v1/x.exe",
            "https://git.gtahub.st/skuza/vodka/releases",
            "http://github.com/MiguelMfb/vodka-4GB-low-specs/releases/download/x/y",
            "https://github.com/MiguelMfb/vodka-4GB-low-specs-evil/releases/download/x/y",
        ] {
            assert!(!response_host(&Url::parse(bad).unwrap()), "{bad}");
        }
        assert!(response_host(&Url::parse(API).unwrap()));
    }

    #[test]
    fn checksum_rejects_ambiguity_and_bad_hashes() {
        let good = format!("{}  file.exe\n", "a".repeat(64));
        assert_eq!(checksum(&good, "file.exe").unwrap(), "a".repeat(64));
        assert!(checksum(&(good.clone() + &good), "file.exe").is_err());
        assert!(checksum("abc  file.exe", "file.exe").is_err());
        assert!(checksum(&good, "other.exe").is_err());
    }
}
