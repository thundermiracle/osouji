// Builds one DMG that runs on both Apple silicon and Intel Macs (a universal app), and writes a
// manifest with its size, SHA-256 and the architectures inside: pnpm run package:macos:dmg
import { execFile, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdir, mkdtemp, readdir, readFile, rmdir, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { promisify } from "node:util";

const TARGET = "universal-apple-darwin";
/** What the app's executable must hold, as `lipo -archs` lists it. */
const ARCHITECTURES = ["arm64", "x86_64"];

const workspaceRoot = path.resolve(path.dirname(new URL(import.meta.url).pathname), "..");
const tauriConfigPath = path.join(workspaceRoot, "src-tauri", "tauri.conf.json");
const bundleDir = path.join(workspaceRoot, "src-tauri", "target", TARGET, "release", "bundle");
const dmgOutputDir = path.join(bundleDir, "dmg");
const manifestOutputPath = path.join(workspaceRoot, "dist", "macos", "dmg-manifest.json");

async function main() {
  if (process.platform !== "darwin") {
    throw new Error("macOS packaging is only supported on darwin hosts.");
  }

  await runCommand("pnpm", ["exec", "tauri", "build", "--target", TARGET, "--bundles", "dmg"]);

  const tauriConfig = await loadTauriConfig(tauriConfigPath);
  const dmgArtifact = await findLatestDmgArtifact(dmgOutputDir);
  // Checked in the DMG itself, as people get it; the build removes the app it was made from.
  const architectures = await architecturesInDmg(
    dmgArtifact.absolutePath,
    `${tauriConfig.productName}.app`,
  );
  const missing = ARCHITECTURES.filter((architecture) => !architectures.includes(architecture));
  if (missing.length > 0) {
    throw new Error(
      `The app is missing ${missing.join(", ")}: it holds ${architectures.join(", ")}.`,
    );
  }

  const artifactStats = await stat(dmgArtifact.absolutePath);
  const sha256 = await sha256File(dmgArtifact.absolutePath);

  const manifest = {
    generated_at_iso: new Date().toISOString(),
    product_name: tauriConfig.productName,
    version: tauriConfig.version,
    identifier: tauriConfig.identifier,
    architectures,
    artifact: {
      file_name: dmgArtifact.fileName,
      relative_path: path.relative(workspaceRoot, dmgArtifact.absolutePath),
      bytes: artifactStats.size,
      sha256,
    },
  };

  await mkdir(path.dirname(manifestOutputPath), { recursive: true });
  await writeFile(manifestOutputPath, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");

  console.log(`DMG packaged: ${manifest.artifact.relative_path} (${architectures.join(", ")})`);
  console.log(`Manifest written: ${path.relative(workspaceRoot, manifestOutputPath)}`);
}

async function runCommand(command, args) {
  await new Promise((resolve, reject) => {
    const child = spawn(command, args, {
      cwd: workspaceRoot,
      stdio: "inherit",
      env: process.env,
    });

    child.on("error", (error) => reject(error));
    child.on("close", (code) => {
      if (code === 0) {
        resolve();
        return;
      }

      reject(new Error(`Command failed with exit code ${code}: ${command} ${args.join(" ")}`));
    });
  });
}

/** The architectures of `appName` in the DMG, mounted read-only and out of Finder's sight. */
async function architecturesInDmg(dmg, appName) {
  const run = promisify(execFile);
  const mountPoint = await mkdtemp(path.join(tmpdir(), "osouji-dmg-"));
  await run("hdiutil", [
    "attach",
    "-nobrowse",
    "-readonly",
    "-noautoopen",
    "-mountpoint",
    mountPoint,
    dmg,
  ]);
  try {
    return await architecturesOf(path.join(mountPoint, appName));
  } finally {
    await run("hdiutil", ["detach", mountPoint]);
    await rmdir(mountPoint);
  }
}

/** The architectures of the app's executable, the one its Info.plist names. */
async function architecturesOf(app) {
  const run = promisify(execFile);
  const infoPlist = path.join(app, "Contents", "Info.plist");
  const { stdout: name } = await run("plutil", [
    "-extract",
    "CFBundleExecutable",
    "raw",
    "-o",
    "-",
    infoPlist,
  ]);
  const executable = path.join(app, "Contents", "MacOS", name.trim());
  const { stdout } = await run("lipo", ["-archs", executable]);
  return stdout.trim().split(/\s+/).sort();
}

async function findLatestDmgArtifact(outputDir) {
  const entries = await readdir(outputDir, { withFileTypes: true });
  const dmgFiles = entries.filter((entry) => entry.isFile() && entry.name.endsWith(".dmg"));
  if (dmgFiles.length === 0) {
    throw new Error(`No DMG artifact found under '${outputDir}'.`);
  }

  const withStats = await Promise.all(
    dmgFiles.map(async (entry) => {
      const absolutePath = path.join(outputDir, entry.name);
      const details = await stat(absolutePath);
      return {
        fileName: entry.name,
        absolutePath,
        modifiedMs: details.mtimeMs,
      };
    }),
  );

  withStats.sort((left, right) => right.modifiedMs - left.modifiedMs);
  return withStats[0];
}

async function sha256File(filePath) {
  const hash = createHash("sha256");
  const stream = createReadStream(filePath);

  await new Promise((resolve, reject) => {
    stream.on("data", (chunk) => hash.update(chunk));
    stream.on("end", resolve);
    stream.on("error", reject);
  });

  return hash.digest("hex");
}

async function loadTauriConfig(configPath) {
  const payload = await readFile(configPath, "utf8");
  return JSON.parse(payload);
}

main().catch((error) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
});
