#!/usr/bin/env node
// 跨平台构建 vigil-mcp sidecar，并按 Tauri 的 externalBin 命名规则放到 binaries/。
import { chmodSync, copyFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const profile = process.argv[2] === "debug" ? "debug" : "release";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const srcTauri = join(root, "src-tauri");
const binaries = join(srcTauri, "binaries");

function run(command, args, options = {}) {
  const result = spawnSync(command, args, {
    stdio: "inherit",
    ...options,
  });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
  return (result.stdout ?? "").toString();
}

function rustcHostTriple() {
  const output = run("rustc", ["-vV"], { stdio: "pipe", encoding: "utf8" });
  const match = output.match(/^host: (\S+)$/m);
  if (!match) throw new Error("cannot determine rustc host triple");
  return match[1];
}

const targetTriple = (process.env.TARGET_TRIPLE || "").trim() || rustcHostTriple();
const exeSuffix = targetTriple.includes("windows") ? ".exe" : "";
const sidecar = join(binaries, `vigil-mcp-${targetTriple}${exeSuffix}`);

function buildFor(target) {
  const args = ["build"];
  if (profile === "release") args.push("--release");
  args.push("--bin", "vigil-mcp", "--target", target);
  run("cargo", args, { cwd: srcTauri });
  const suffix = target.includes("windows") ? ".exe" : "";
  return join(srcTauri, "target", target, profile, `vigil-mcp${suffix}`);
}

mkdirSync(binaries, { recursive: true });
// tauri-build 在编译整个 crate（包括 sidecar 自身）时就要求 externalBin 存在，
// 因此先在目标位置放一个占位文件，构建完成后再用真实产物覆盖。
if (!existsSync(sidecar)) {
  writeFileSync(sidecar, "");
  if (!exeSuffix) chmodSync(sidecar, 0o755);
}

if (targetTriple === "universal-apple-darwin") {
  const arm = buildFor("aarch64-apple-darwin");
  const intel = buildFor("x86_64-apple-darwin");
  run("lipo", ["-create", "-output", sidecar, arm, intel]);
  chmodSync(sidecar, 0o755);
} else {
  copyFileSync(buildFor(targetTriple), sidecar);
  if (!exeSuffix) chmodSync(sidecar, 0o755);
}

console.log(`sidecar ready: ${sidecar}`);
