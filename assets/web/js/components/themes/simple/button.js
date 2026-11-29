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
 * Configuration and behavior definition for the Simple theme.
 *
 * @type {{
 *   name: string,
 *   cssPath: string,
 *   init: (container: HTMLElement) => void
 * }}
 */
export const themeConfig = {
    name: "simple",
    cssPath: "/js/components/themes/simple/button.css",

    /**
     * Initializes any theme-specific DOM overlay elements.
     *
     * @param {HTMLElement} _container The button container element inside shadow DOM.
     * @returns {void}
     */
    init(_container) {
        // Simple theme has no extra DOM overlays
    },
};

// @license-end
