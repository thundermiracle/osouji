use std::collections::{BTreeMap, HashSet};
use std::io;
use std::time::Duration;

use serde::Deserialize;

use super::cleaner::FailureReason;
use super::scanner::ScanIssue;
use super::{RegisteredItem, Tool, Tools};
use crate::domain::{CategoryId, CleanupItem, ItemHint};
use crate::infra::spotlight::parse_date;

/// What stands for the build cache and for each image where other items have a path.
const BUILD_CACHE: &str = "docker:build-cache";
const IMAGE: &str = "docker:image:";

/// How long docker may take to answer a question, and to remove something.
const LOOK: Duration = Duration::from_secs(30);
const REMOVE: Duration = Duration::from_secs(30 * 60);

/// What docker says when nothing answers on its socket, as when Docker Desktop isn't running.
const NOT_RUNNING: &str = "Cannot connect to the Docker daemon";

/// A line of `docker image ls --format json`: an image under one of its names.
#[derive(Deserialize)]
struct ImageLine {
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "Repository")]
    repository: String,
    #[serde(rename = "Tag")]
    tag: String,
    #[serde(rename = "Size")]
    size: String,
    #[serde(rename = "CreatedAt")]
    created_at: String,
}

/// An image with every name it goes by.
struct Image {
    id: String,
    /// `repository:tag` for each name; none for an image that lost its names.
    names: Vec<String>,
    size_bytes: u64,
    created_ms: Option<i64>,
}

/// Docker's build cache and the images no container uses, read through the docker command:
/// they live in Docker's own disk image, not as files. Docker counts as missing without a
/// docker command, as not running when nothing answers on its socket, and as failing when it
/// answers with an error or not in time. Listing the images tells which; `docker system df`
/// would too, but one broken container makes it fail altogether.
pub fn scan(tools: &dyn Tools) -> (Vec<CleanupItem>, Option<ScanIssue>) {
    let listed = tools.run(
        Tool::Docker,
        &["image", "ls", "--no-trunc", "--format", "json"],
        LOOK,
    );
    let images = match listed {
        Ok(output) if output.success => parse_images(&output.stdout),
        Ok(output) if output.stderr.contains(NOT_RUNNING) => {
            return (Vec::new(), Some(ScanIssue::NotRunning));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return (Vec::new(), Some(ScanIssue::ToolMissing));
        }
        _ => return (Vec::new(), Some(ScanIssue::ToolFailed)),
    };
    let mut items: Vec<CleanupItem> = build_cache_bytes(tools)
        .filter(|bytes| *bytes > 0)
        .map(build_cache_item)
        .into_iter()
        .collect();
    // Images in use aren't listed. When nobody can tell which are, none can be checked.
    let used = used_image_ids(tools);
    items.extend(
        images
            .into_iter()
            .filter(|image| used.as_ref().is_none_or(|used| !used.contains(&image.id)))
            .map(|image| image_item(image, used.is_some())),
    );
    (items, None)
}

/// Removes the build cache or an image the scan listed, for good, and says how much that freed.
/// An image is looked up again first: it must still be there and no container may use it now,
/// which docker refuses anyway, as it's never forced. It goes under every name it has now, so
/// no name is left holding it.
pub fn clean(
    item: &RegisteredItem,
    tools: &dyn Tools,
) -> Result<u64, (FailureReason, Option<String>)> {
    let locator = item.path.to_str().unwrap_or_default();
    if locator == BUILD_CACHE {
        let stdout = run(tools, &["builder", "prune", "--all", "--force"], REMOVE)
            .map_err(|detail| (FailureReason::Failed, Some(detail)))?;
        return Ok(reclaimed_bytes(&stdout).unwrap_or(item.size_bytes));
    }
    let Some(id) = locator.strip_prefix(IMAGE) else {
        return Err((FailureReason::Refused, None));
    };
    let image = images(tools)
        .map_err(|detail| (FailureReason::Failed, Some(detail)))?
        .into_iter()
        .find(|image| image.id == id)
        .ok_or((FailureReason::Missing, None))?;
    match used_image_ids(tools) {
        None => {
            return Err((
                FailureReason::Refused,
                Some("the containers can't be listed".to_owned()),
            ));
        }
        Some(used) if used.contains(id) => return Err((FailureReason::InUse, None)),
        Some(_) => {}
    }
    let names = if image.names.is_empty() {
        vec![image.id.clone()]
    } else {
        image.names.clone()
    };
    let mut args = vec!["image", "rm"];
    args.extend(names.iter().map(String::as_str));
    run(tools, &args, REMOVE).map_err(|detail| {
        let in_use =
            detail.contains("is using its referenced image") || detail.contains("is being used by");
        let reason = if in_use {
            FailureReason::InUse
        } else {
            FailureReason::Failed
        };
        (reason, Some(detail))
    })?;
    Ok(item.size_bytes)
}

/// Runs docker, giving what it printed, or why it failed.
fn run(tools: &dyn Tools, args: &[&str], timeout: Duration) -> Result<String, String> {
    match tools.run(Tool::Docker, args, timeout) {
        Ok(output) if output.success => Ok(output.stdout),
        Ok(output) => Err(output.stderr.trim().to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// What the build cache would free, from the `Reclaimable:` line `docker builder du` ends
/// with. It asks the same builder `docker builder prune` empties. None when docker can't say,
/// as without buildx; the images are listed all the same.
fn build_cache_bytes(tools: &dyn Tools) -> Option<u64> {
    let stdout = run(tools, &["builder", "du"], LOOK).ok()?;
    stdout.lines().find_map(|line| {
        line.trim()
            .strip_prefix("Reclaimable:")
            .and_then(parse_size)
    })
}

/// Every image, once each with all its names, oldest name first as docker lists them.
fn images(tools: &dyn Tools) -> Result<Vec<Image>, String> {
    let stdout = run(
        tools,
        &["image", "ls", "--no-trunc", "--format", "json"],
        LOOK,
    )?;
    Ok(parse_images(&stdout))
}

fn parse_images(stdout: &str) -> Vec<Image> {
    let mut by_id: BTreeMap<String, Image> = BTreeMap::new();
    for line in stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<ImageLine>(line).ok())
    {
        let image = by_id.entry(line.id.clone()).or_insert_with(|| Image {
            id: line.id.clone(),
            names: Vec::new(),
            size_bytes: parse_size(&line.size).unwrap_or(0),
            created_ms: parse_date(&line.created_at),
        });
        if line.repository != "<none>" && line.tag != "<none>" {
            image
                .names
                .push(format!("{}:{}", line.repository, line.tag));
        }
    }
    by_id.into_values().collect()
}

/// The images that containers, running or stopped, are made from; `None` when docker can't
/// list the containers.
fn used_image_ids(tools: &dyn Tools) -> Option<HashSet<String>> {
    let containers = run(tools, &["ps", "--all", "--quiet", "--no-trunc"], LOOK).ok()?;
    let ids: Vec<&str> = containers.split_whitespace().collect();
    if ids.is_empty() {
        return Some(HashSet::new());
    }
    let mut args = vec!["container", "inspect", "--format", "{{.Image}}"];
    args.extend(ids);
    let images = run(tools, &args, LOOK).ok()?;
    Some(images.split_whitespace().map(str::to_owned).collect())
}

/// Reads a size as docker prints it: `435MB` and `1.2GB` count in thousands, `512KiB` in 1024s.
fn parse_size(text: &str) -> Option<u64> {
    let text = text.trim();
    let split = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let number: f64 = number.parse().ok()?;
    let factor = match unit.trim() {
        "" | "B" => 1.0,
        "kB" | "KB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        "TB" => 1e12,
        "KiB" => 1024.0,
        "MiB" => 1024.0 * 1024.0,
        "GiB" => 1024.0 * 1024.0 * 1024.0,
        "TiB" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((number * factor).round() as u64)
}

/// What a prune says it freed: `Total reclaimed space: 13.9GB`, or `Total: 13.9GB` from buildx.
fn reclaimed_bytes(stdout: &str) -> Option<u64> {
    stdout.lines().find_map(|line| {
        let line = line.trim();
        line.strip_prefix("Total reclaimed space:")
            .or_else(|| line.strip_prefix("Total:"))
            .and_then(parse_size)
    })
}

/// An image id as docker shows it short: 12 hex digits without `sha256:`.
fn short_id(id: &str) -> &str {
    let hex = id.strip_prefix("sha256:").unwrap_or(id);
    hex.get(..12).unwrap_or(hex)
}

fn build_cache_item(bytes: u64) -> CleanupItem {
    command_item(
        BUILD_CACHE.to_owned(),
        "build-cache".to_owned(),
        Some("ビルドキャッシュ"),
        bytes,
        None,
        None,
        "docker builder prune --all --force".to_owned(),
    )
}

fn image_item(image: Image, usage_known: bool) -> CleanupItem {
    let hint = if usage_known {
        ItemHint::DockerImage
    } else {
        ItemHint::DockerUsageUnknown
    };
    let shown = if image.names.is_empty() {
        vec![short_id(&image.id).to_owned()]
    } else {
        image.names.clone()
    };
    let name = image
        .names
        .first()
        .cloned()
        .unwrap_or_else(|| format!("<none> ({})", short_id(&image.id)));
    command_item(
        format!("{IMAGE}{}", image.id),
        name,
        None,
        image.size_bytes,
        image.created_ms,
        Some(hint),
        format!("docker image rm {}", shown.join(" ")),
    )
}

fn command_item(
    locator: String,
    name: String,
    tool: Option<&str>,
    size_bytes: u64,
    created_ms: Option<i64>,
    hint: Option<ItemHint>,
    command: String,
) -> CleanupItem {
    CleanupItem {
        id: locator.clone(),
        category: CategoryId::Docker,
        path: locator,
        name,
        project: None,
        tool: tool.map(str::to_owned),
        bundle_id: None,
        version: None,
        related: Vec::new(),
        related_bytes: 0,
        size_bytes,
        file_count: 0,
        last_modified_ms: created_ms,
        added_ms: None,
        last_used_ms: None,
        default_selected: CategoryId::Docker.preselects(hint),
        removable: !hint.is_some_and(ItemHint::blocks_removal),
        hint,
        command: Some(command),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::test_support::FakeTools;

    const BUILDER_DU: &str = "ID\tRECLAIMABLE\tSIZE\tLAST ACCESSED\n\
        x2gk7k4qnxnupe1fxu2x2bm3m\ttrue\t13.9GB\t2 weeks ago\n\
        Reclaimable:\t13.9GB\n\
        Total:\t13.9GB\n";
    const POSTGRES: &str =
        "sha256:1111111111111111111111111111111111111111111111111111111111111111";
    const REDIS: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
    const NGINX: &str = "sha256:3333333333333333333333333333333333333333333333333333333333333333";

    fn image_line(id: &str, repository: &str, tag: &str, size: &str) -> String {
        format!(
            r#"{{"Containers":"N/A","CreatedAt":"2026-08-01 10:00:00 +0900 JST","CreatedSince":"4 months ago","Digest":"<none>","ID":"{id}","Repository":"{repository}","SharedSize":"N/A","Size":"{size}","Tag":"{tag}","UniqueSize":"N/A","VirtualSize":"{size}"}}"#
        )
    }

    fn image_list() -> String {
        [
            image_line(POSTGRES, "postgres", "16.10", "435MB"),
            image_line(POSTGRES, "postgres", "16", "435MB"),
            image_line(REDIS, "redis", "8.2.2", "140MB"),
            image_line(NGINX, "<none>", "<none>", "1.1GB"),
        ]
        .join("\n")
    }

    /// Docker running, with a stopped container made from redis.
    fn running_docker() -> FakeTools {
        FakeTools::default()
            .answer("docker builder du", BUILDER_DU)
            .answer("docker image ls", &image_list())
            .answer("docker ps", "abc123\n")
            .answer("docker container inspect", &format!("{REDIS}\n"))
    }

    fn registered(locator: &str, size_bytes: u64) -> RegisteredItem {
        RegisteredItem {
            path: PathBuf::from(locator),
            category: CategoryId::Docker,
            size_bytes,
            bundle_id: None,
            related: Vec::new(),
            related_bytes: 0,
        }
    }

    #[test]
    fn lists_the_build_cache_checked_and_unused_images_unchecked() {
        let (items, issue) = scan(&running_docker());

        assert_eq!(issue, None);
        let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(
            names,
            ["build-cache", "postgres:16.10", "<none> (333333333333)"],
            "redis is used by a container"
        );
        let cache = &items[0];
        assert_eq!(cache.size_bytes, 13_900_000_000);
        assert!(cache.default_selected);
        assert_eq!(
            cache.command.as_deref(),
            Some("docker builder prune --all --force")
        );
        let postgres = &items[1];
        assert_eq!(postgres.size_bytes, 435_000_000);
        assert_eq!(postgres.hint, Some(ItemHint::DockerImage));
        assert!(postgres.removable);
        assert!(!postgres.default_selected);
        assert!(postgres.last_modified_ms.is_some());
        assert_eq!(
            postgres.command.as_deref(),
            Some("docker image rm postgres:16.10 postgres:16")
        );
        assert_eq!(
            items[2].command.as_deref(),
            Some("docker image rm 333333333333")
        );
    }

    #[test]
    fn says_whether_docker_is_missing_not_running_or_failing() {
        assert_eq!(scan(&FakeTools::default()).1, Some(ScanIssue::ToolMissing));
        let stopped = FakeTools::default().refuse(
            "docker image ls",
            "Cannot connect to the Docker daemon at unix:///Users/me/.docker/run/docker.sock. \
             Is the docker daemon running?",
        );
        assert_eq!(scan(&stopped), (Vec::new(), Some(ScanIssue::NotRunning)));
        let failing = FakeTools::default().refuse(
            "docker image ls",
            "Error response from daemon: write /var/lib/docker: no space left on device",
        );
        assert_eq!(scan(&failing), (Vec::new(), Some(ScanIssue::ToolFailed)));
    }

    #[test]
    fn still_lists_everything_while_a_broken_container_breaks_docker_system_df() {
        let tools = running_docker().refuse(
            "docker system df",
            "Error response from daemon: failed to retrieve container list: rw layer snapshot \
             not found for container b9e86c5beb8e",
        );

        let (items, issue) = scan(&tools);

        assert_eq!(issue, None);
        assert_eq!(
            items.len(),
            3,
            "the build cache, postgres and the unnamed image"
        );
        assert!(
            !tools
                .calls()
                .iter()
                .any(|call| call.starts_with("docker system df"))
        );
    }

    #[test]
    fn lists_the_images_without_a_build_cache_to_free_or_measure() {
        let empty =
            running_docker().answer("docker builder du", "Reclaimable:\t0B\nTotal:\t\t0B\n");
        let no_buildx = running_docker().refuse("docker builder du", "unknown command");

        for tools in [empty, no_buildx] {
            let (items, issue) = scan(&tools);

            assert_eq!(issue, None);
            let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
            assert_eq!(names, ["postgres:16.10", "<none> (333333333333)"]);
        }
    }

    #[test]
    fn leaves_images_unchecked_and_locked_when_the_containers_cant_be_listed() {
        let tools = FakeTools::default()
            .answer("docker builder du", BUILDER_DU)
            .answer("docker image ls", &image_list())
            .refuse("docker ps", "rw layer snapshot not found");

        let (items, _) = scan(&tools);

        let images: Vec<&CleanupItem> = items.iter().filter(|item| item.hint.is_some()).collect();
        assert_eq!(images.len(), 3, "redis too: nobody can tell it's used");
        assert!(images.iter().all(|item| !item.removable));
        assert!(
            images
                .iter()
                .all(|item| item.hint == Some(ItemHint::DockerUsageUnknown))
        );
    }

    #[test]
    fn prunes_the_build_cache_and_says_what_it_freed() {
        let tools = running_docker().answer(
            "docker builder prune",
            "ID\tRECLAIMABLE\tSIZE\nabc\ttrue\t1GB\nTotal reclaimed space: 12.5GB\n",
        );

        let freed = clean(&registered(BUILD_CACHE, 13_900_000_000), &tools);

        assert_eq!(freed, Ok(12_500_000_000));
        assert!(
            tools
                .calls()
                .contains(&"docker builder prune --all --force".to_owned())
        );
    }

    #[test]
    fn removes_an_image_under_every_name_it_has_now_without_forcing() {
        let tools = running_docker().answer("docker image rm", "Untagged: postgres:16.10\n");

        let freed = clean(
            &registered(&format!("{IMAGE}{POSTGRES}"), 435_000_000),
            &tools,
        );

        assert_eq!(freed, Ok(435_000_000));
        let removal = tools
            .calls()
            .into_iter()
            .find(|call| call.starts_with("docker image rm"))
            .expect("removed");
        assert_eq!(removal, "docker image rm postgres:16.10 postgres:16");
        assert!(!removal.contains("-f"));
    }

    #[test]
    fn removes_an_image_without_names_by_its_id() {
        let tools = running_docker().answer("docker image rm", "Deleted\n");

        clean(&registered(&format!("{IMAGE}{NGINX}"), 1), &tools).expect("removed");

        assert!(tools.calls().contains(&format!("docker image rm {NGINX}")));
    }

    #[test]
    fn refuses_an_image_a_container_uses_now() {
        let tools = running_docker();

        let outcome = clean(&registered(&format!("{IMAGE}{REDIS}"), 1), &tools);

        assert_eq!(outcome, Err((FailureReason::InUse, None)));
        assert!(
            !tools
                .calls()
                .iter()
                .any(|call| call.starts_with("docker image rm"))
        );
    }

    #[test]
    fn reports_docker_refusing_an_image_in_use() {
        let tools = running_docker().refuse(
            "docker image rm",
            "Error response from daemon: conflict: unable to remove repository reference \
             \"postgres:16\" (must force) - container 9f is using its referenced image 1111",
        );

        let outcome = clean(&registered(&format!("{IMAGE}{POSTGRES}"), 1), &tools);

        assert_eq!(
            outcome.map_err(|(reason, _)| reason),
            Err(FailureReason::InUse)
        );
    }

    #[test]
    fn reports_an_image_already_gone_and_refuses_anything_else() {
        let gone = format!("{IMAGE}sha256:{}", "9".repeat(64));
        assert_eq!(
            clean(&registered(&gone, 1), &running_docker()),
            Err((FailureReason::Missing, None))
        );
        assert_eq!(
            clean(&registered("/Users/me/Documents", 1), &running_docker()),
            Err((FailureReason::Refused, None))
        );
    }

    #[test]
    fn reads_docker_sizes() {
        assert_eq!(parse_size("435MB"), Some(435_000_000));
        assert_eq!(parse_size("1.2GB"), Some(1_200_000_000));
        assert_eq!(parse_size("512kB"), Some(512_000));
        assert_eq!(parse_size("2KiB"), Some(2_048));
        assert_eq!(parse_size("0B"), Some(0));
        assert_eq!(parse_size("N/A"), None);
    }
}
