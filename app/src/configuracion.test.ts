// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 NCS Developer
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const conf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));

describe("tauri.conf.json (cero red)", () => {
  it("no declara plugins ni artefactos de actualización", () => {
    expect(conf.plugins).toBeUndefined();
    expect(conf.bundle.createUpdaterArtifacts).toBeUndefined();
  });
  it("la CSP de producción no permite ningún origen remoto", () => {
    const csp: string = conf.app.security.csp;
    expect(csp).not.toMatch(/https?:\/\/(?!ipc\.localhost)/);
    expect(csp).not.toMatch(/ws:|wss:/);
  });
  it("devCsp solo agrega ws://localhost:1431 y ningún http(s) externo", () => {
    const dev: string = conf.app.security.devCsp;
    expect(dev).not.toMatch(/https?:\/\/(?!ipc\.localhost)/);
    expect(dev.replace("ws://localhost:1431", "")).not.toMatch(/wss?:/);
  });
  it("entitlements: exactamente las tres permitidas (sin network.server)", () => {
    const plist = readFileSync("src-tauri/Entitlements.plist", "utf8");
    const claves = [...plist.matchAll(/<key>([^<]+)<\/key>\s*<true\/>/g)].map((m) => m[1]).sort();
    expect(claves).toEqual([
      "com.apple.security.app-sandbox",
      "com.apple.security.files.user-selected.read-write",
      "com.apple.security.network.client",
    ]);
    expect([...plist.matchAll(/<key>/g)].length).toBe(3);
    expect(plist).not.toContain("network.server");
  });
  it("capabilities: exactamente los cuatro permisos", () => {
    const cap = JSON.parse(readFileSync("src-tauri/capabilities/default.json", "utf8"));
    expect([...cap.permissions].sort()).toEqual(
      ["core:default", "dialog:allow-open", "dialog:allow-save", "opener:allow-reveal-item-in-dir"].sort(),
    );
  });
  it("usa el sandbox con las entitlements declaradas", () => {
    expect(conf.bundle.macOS.entitlements).toBe("Entitlements.plist");
    expect(conf.identifier).toBe("cl.ncsconsulting.lupa");
  });
});
