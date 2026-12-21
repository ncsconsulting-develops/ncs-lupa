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
  it("usa el sandbox con las entitlements declaradas", () => {
    expect(conf.bundle.macOS.entitlements).toBe("Entitlements.plist");
    expect(conf.identifier).toBe("cl.ncsconsulting.lupa");
  });
});
