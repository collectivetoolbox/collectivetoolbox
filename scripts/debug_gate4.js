// @license magnet:?xt=urn:btih:0b31508aeb0634b347b8270c7bee4d411b5d4109&dn=agpl-3.0.txt AGPL-v3-or-Later
/* SPDX-License-Identifier: AGPL-3.0-or-later */
/*
 * This file is part of Collective Toolbox, a database and document workspace and utilities.
 * Copyright (C) 2026 Collective Toolbox Developers
 * Contact: info@collectivetoolbox.com
 *
 * This program is free software: you can redistribute it and/or modify it under
 * the terms of the GNU Affero General Public License as published by the Free
 * Software Foundation, either version 3 of the License, or (at your option) any
 * later version.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT ANY
 * WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
 * A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License along
 * with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

const { chromium } = require("/usr/local/lib/node_modules/playwright");

(async () => {
  const browser = await chromium.launch({ headless: true });
  const page = await browser.newPage();
  console.log("Navigating to v86 VM on server port 18999...");
  await page.goto("http://127.0.0.1:18999/index.html?profile=guix", { waitUntil: "networkidle" });

  console.log("Waiting 30 seconds for VM to boot...");
  await page.waitForTimeout(30000);

  const diag = await page.evaluate(() => {
    const vga = window.emulator ? window.emulator.vga : null;
    const canvas = document.querySelector("canvas");
    let ctxData = null;
    if (canvas) {
      const ctx = canvas.getContext("2d");
      const img = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      let nonZero = 0;
      for (let i = 0; i < img.length; i += 4) {
        if (img[i] > 0 || img[i+1] > 0 || img[i+2] > 0) nonZero++;
      }
      ctxData = { width: canvas.width, height: canvas.height, styleDisplay: canvas.style.display, nonZero };
    }
    return {
      hasEmulator: !!window.emulator,
      hasVga: !!vga,
      graphical_mode: vga ? vga.graphical_mode : null,
      svga_enabled: vga ? vga.svga_enabled : null,
      svga_width: vga ? vga.svga_width : null,
      svga_height: vga ? vga.svga_height : null,
      svga_bpp: vga ? vga.svga_bpp : null,
      canvasInfo: ctxData
    };
  });

  console.log("=== V86 VGA DIAGNOSTIC ===");
  console.log(JSON.stringify(diag, null, 2));
  console.log("==========================");

  await browser.close();
})();

// @license-end
