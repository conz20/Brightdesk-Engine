import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const workflow = readFileSync(new URL("../.github/workflows/dependency-usage.yml", import.meta.url), "utf8");

test("dependency audit pins the cargo-machete release and its official archive checksum", () => {
  assert.match(workflow, /cargo-machete 0\.10\.1/);
  assert.match(workflow, /releases\/download\/v0\.10\.1\/cargo-machete-v0\.10\.1-x86_64-unknown-linux-musl\.tar\.gz/);
  assert.match(workflow, /785d381985140ffa172246d82089adeb7f2eb9c774d961c48f77a4494023afb5/);
  assert.match(workflow, /--with-metadata \./);
});

test("dependency audit uses the pinned Rust workspace toolchain and read-only repository permissions", () => {
  assert.match(workflow, /toolchain: 1\.100\.1/);
  assert.match(workflow, /permissions:\s*\n\s+contents:\s*read/);
  assert.match(workflow, /pull_request:/);
  assert.match(workflow, /push:\s*\n\s+branches: \[main\]/);
  assert.doesNotMatch(workflow, /contents:\s*write/);
});
