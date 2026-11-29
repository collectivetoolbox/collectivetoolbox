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

/**
 * Sidebar interaction logic
 */
import { $$ } from './utilities.js';

/**
 * Initialize the sidebar toggle button and hidden state.
 *
 * @returns {void}
 */
export function setupSidebarToggle() {
    const toggle = $$('[href="#sidebar"]')[0];
    const sidebar = document.getElementById("sidebar");
    if (!toggle || !sidebar) return;

    const removeFragment = () => {
        if (window.location.hash === "#sidebar") {
            history.replaceState(
                null,
                "",
                window.location.pathname + window.location.search
            );
        }
    };

    sidebar.classList.add("sidebar-js-enabled");
    sidebar.style.display = "none";
    sidebar.style.transform = "translateX(110%)";
    sidebar.style.transition = sidebar.style.transition || "transform 200ms ease-in-out";
    sidebar.style.willChange = "transform";
    sidebar.setAttribute("aria-hidden", "true");
    toggle.setAttribute("aria-expanded", "false");
    sidebar.classList.remove("sidebar-open");

    removeFragment();
}

/**
 * Open or close the sidebar drawer.
 *
 * @param {boolean} v
 * @returns {void}
 */
export function sidebarSetOpen(v) {
    const toggle = $$('[href="#sidebar"]')[0];
    const sidebar = document.getElementById("sidebar");
    if (!toggle || !sidebar) return;

    const open = !!v;
    if (open) {
        sidebar.style.display = "block";
        window.setTimeout(() => {
            sidebar.style.transform = "translateX(0)";
            sidebar.setAttribute("aria-hidden", "false");
            toggle.setAttribute("aria-expanded", "true");
            sidebar.classList.add("sidebar-open");
        }, 10);
    } else {
        sidebar.style.transform = "translateX(110%)";
        sidebar.setAttribute("aria-hidden", "true");
        toggle.setAttribute("aria-expanded", "false");
        sidebar.classList.remove("sidebar-open");
        window.setTimeout(() => {
            sidebar.style.display = "none";
        }, 200);
    }
}

// @license-end
