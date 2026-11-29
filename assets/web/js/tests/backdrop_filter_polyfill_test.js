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

// deno-lint-ignore-file require-jsdoc
import {
    refreshScrollBounds,
    relatchHelpersInSubtree,
    scanAndSync,
    syncElement,
} from "../backdrop-filter-polyfill.js";

/**
 * Minimal CSSStyleDeclaration mock for unit-testing polyfill style transfers.
 */
class MockStyle {
    constructor() {
        /** @type {Map<string, string>} */
        this._props = new Map();
    }

    /**
     * @param {string} name
     * @returns {string}
     */
    getPropertyValue(name) {
        return this._props.get(name) || "";
    }

    /**
     * @param {string} _name
     * @returns {string}
     */
    getPropertyPriority(_name) {
        return "";
    }

    /**
     * @param {string} name
     * @param {string} value
     * @returns {void}
     */
    setProperty(name, value) {
        this._props.set(name, String(value));
    }

    /**
     * @param {string} name
     * @returns {string}
     */
    removeProperty(name) {
        const old = this._props.get(name) || "";
        this._props.delete(name);
        return old;
    }

    /**
     * @returns {string}
     */
    toCssText() {
        /** @type {string[]} */
        const parts = [];
        for (const [k, v] of this._props.entries()) {
            parts.push(`${k}: ${v}`);
        }
        return parts.join("; ");
    }
}

/**
 * Minimal HTMLElement mock supporting DOM tree operations and computed styles.
 */
class MockElement {
    /**
     * @param {string} tagName
     */
    constructor(tagName) {
        this.nodeType = 1;
        this.tagName = tagName.toUpperCase();
        this.id = "";
        /** @type {MockElement | null} */
        this.parentElement = null;
        /** @type {MockElement[]} */
        this.children = [];
        this.style = new MockStyle();
        /** @type {Map<string, string>} */
        this._attrs = new Map();
        /** @type {Set<string>} */
        this._classes = new Set();
        this.textContent = "";
        this.clientWidth = 200;
        this.scrollWidth = 200;
        this.clientHeight = 100;
        this.scrollHeight = 100;
        this.offsetHeight = 100;
        /** @type {Record<string, string>} */
        this.stylesheetRules = {};

        const classes = this._classes;
        this.classList = {
            /** @param {string} c */
            add(c) {
                classes.add(c);
            },
            /** @param {string} c */
            remove(c) {
                classes.delete(c);
            },
            /** @param {string} c */
            contains(c) {
                return classes.has(c);
            },
        };
    }

    /**
     * @returns {string}
     */
    get className() {
        return Array.from(this._classes).join(" ");
    }

    /**
     * @param {string} val
     */
    set className(val) {
        this._classes.clear();
        for (const part of String(val).split(/\s+/)) {
            if (part) this._classes.add(part);
        }
    }

    /**
     * @returns {MockElement | null}
     */
    get firstElementChild() {
        return this.children.length > 0 ? this.children[0] : null;
    }

    /**
     * @param {MockElement} child
     * @returns {MockElement}
     */
    appendChild(child) {
        if (child.parentElement) {
            child.remove();
        }
        child.parentElement = this;
        this.children.push(child);
        return child;
    }

    remove() {
        if (!this.parentElement) return;
        const idx = this.parentElement.children.indexOf(this);
        if (idx !== -1) {
            this.parentElement.children.splice(idx, 1);
        }
        this.parentElement = null;
    }

    /**
     * @param {string} name
     * @returns {boolean}
     */
    hasAttribute(name) {
        if (name === "style") {
            return this._attrs.has("style") || this.style._props.size > 0;
        }
        return this._attrs.has(name);
    }

    /**
     * @param {string} name
     * @returns {string | null}
     */
    getAttribute(name) {
        if (name === "style") {
            const css = this.style.toCssText();
            if (css) return css;
            return this._attrs.has("style") ? "" : null;
        }
        return this._attrs.has(name) ? (this._attrs.get(name) ?? null) : null;
    }

    /**
     * @param {string} name
     * @param {string} value
     * @returns {void}
     */
    setAttribute(name, value) {
        this._attrs.set(name, String(value));
    }

    /**
     * @param {string} name
     * @returns {void}
     */
    removeAttribute(name) {
        this._attrs.delete(name);
        if (name === "style") {
            this.style._props.clear();
        }
    }

    /**
     * @param {string} selector
     * @returns {MockElement | null}
     */
    closest(selector) {
        const targets = selector.split(",").map((s) => s.trim().toUpperCase());
        if (targets.includes(this.tagName)) {
            return this;
        }
        /** @type {MockElement | null} */
        let curr = this.parentElement;
        while (curr) {
            if (targets.includes(curr.tagName)) {
                return curr;
            }
            curr = curr.parentElement;
        }
        return null;
    }

    /**
     * @param {string} selector
     * @returns {MockElement[]}
     */
    querySelectorAll(selector) {
        /** @type {MockElement[]} */
        const out = [];
        /** @param {MockElement} node */
        const visit = (node) => {
            for (const child of node.children) {
                if (selector === "*") {
                    out.push(child);
                } else if (
                    selector.startsWith(".") &&
                    child.classList.contains(selector.slice(1))
                ) {
                    out.push(child);
                }
                visit(child);
            }
        };
        visit(this);
        return out;
    }
}

/**
 * Installs a clean mock DOM environment before each test.
 *
 * @returns {{ docEl: MockElement, head: MockElement, body: MockElement }}
 */
function setupMockDom() {
    const docEl = new MockElement("html");
    const head = new MockElement("head");
    const body = new MockElement("body");
    docEl.appendChild(head);
    docEl.appendChild(body);

    const g = /** @type {any} */ (globalThis);
    delete g.HTMLElement;

    /** @param {MockElement} el */
    const computeStyle = (el) => {
        /** @param {string} prop */
        const resolve = (prop) => {
            const inlineVal = el.style.getPropertyValue(prop);
            if (inlineVal) return inlineVal;
            return el.stylesheetRules[prop] || "";
        };
        return {
            getPropertyValue(/** @type {string} */ prop) {
                if (prop === "backdrop-filter" || prop === "-webkit-backdrop-filter") {
                    return resolve(prop) || "none";
                }
                return resolve(prop);
            },
            backgroundColor: resolve("background-color") || "rgba(0, 0, 0, 0)",
            backgroundImage: resolve("background-image") || "none",
            backgroundPosition: resolve("background-position") || "0% 0%",
            backgroundSize: resolve("background-size") || "auto",
            backgroundRepeat: resolve("background-repeat") || "repeat",
            backgroundOrigin: resolve("background-origin") || "padding-box",
            backgroundClip: resolve("background-clip") || "border-box",
            backgroundAttachment: resolve("background-attachment") || "scroll",
            backgroundBlendMode: resolve("background-blend-mode") || "normal",
            overflowX: resolve("overflow-x") || "visible",
            overflowY: resolve("overflow-y") || "visible",
        };
    };

    g.document = {
        documentElement: docEl,
        head,
        body,
        /** @param {string} tag */
        createElement(tag) {
            return new MockElement(tag);
        },
        /** @param {string} id */
        getElementById(id) {
            for (const el of docEl.querySelectorAll("*")) {
                if (el.id === id) return el;
            }
            return null;
        },
    };
    g.window = g;
    g.window.getComputedStyle = computeStyle;
    g.getComputedStyle = computeStyle;

    return { docEl, head, body };
}

export function test_syncElement_transfers_container_backdrop_to_end_helper() {
    const { body } = setupMockDom();
    const nav = new MockElement("div");
    nav.stylesheetRules = {
        "backdrop-filter": "blur(80px) saturate(1.2)",
        "background-color": "rgba(255, 255, 255, 0.6)",
    };
    const firstChild = new MockElement("ctb-button");
    nav.appendChild(firstChild);
    body.appendChild(nav);

    syncElement(/** @type {any} */ (nav));

    assertSame(nav.getAttribute("data-backdrop-filter-polyfill-applied"), "true");
    assertSame(nav.firstElementChild, firstChild);
    assertSame(nav.children.length, 2);

    const helper = nav.children[1];
    assert(helper.classList.contains("backdrop-filter-helper"));
    assertSame(helper.style.getPropertyValue("backdrop-filter"), "blur(80px) saturate(1.2)");
    assertSame(helper.style.getPropertyValue("background-color"), "rgba(255, 255, 255, 0.6)");
    assertSame(nav.style.getPropertyValue("backdrop-filter"), "none");
    assertSame(nav.style.getPropertyValue("background-color"), "transparent");
}

export function test_syncElement_polyfills_ctb_menu_and_skips_leaf_controls() {
    const { body } = setupMockDom();

    const menu = new MockElement("ctb-menu");
    menu.stylesheetRules = {
        "backdrop-filter": "blur(12px) saturate(1.3)",
        "background-color": "rgba(24, 24, 27, 0.75)",
    };
    const btn = new MockElement("ctb-button");
    btn.stylesheetRules = { "backdrop-filter": "blur(8px)" };
    const nativeBtn = new MockElement("button");
    nativeBtn.stylesheetRules = { "backdrop-filter": "blur(8px)" };
    nativeBtn.appendChild(new MockElement("img"));
    const input = new MockElement("input");
    input.stylesheetRules = { "backdrop-filter": "blur(16px)" };
    const emptyDiv = new MockElement("div");
    emptyDiv.stylesheetRules = { "backdrop-filter": "blur(10px)" };

    btn.appendChild(nativeBtn);
    menu.appendChild(btn);
    body.appendChild(menu);
    body.appendChild(input);
    body.appendChild(emptyDiv);

    scanAndSync(/** @type {any} */ (body));

    assertSame(menu.getAttribute("data-backdrop-filter-polyfill-applied"), "true");
    assertSame(btn.getAttribute("data-backdrop-filter-polyfill-applied"), null);
    assertSame(nativeBtn.getAttribute("data-backdrop-filter-polyfill-applied"), null);
    assertSame(nativeBtn.getAttribute("style"), null);
    assertSame(input.getAttribute("data-backdrop-filter-polyfill-applied"), null);
    assertSame(emptyDiv.getAttribute("data-backdrop-filter-polyfill-applied"), null);
}

export function test_syncElement_teardown_restores_clean_state_on_theme_change() {
    const { body } = setupMockDom();
    const menu = new MockElement("ctb-menu");
    menu.stylesheetRules = {
        "backdrop-filter": "blur(12px)",
        "background-color": "rgba(255, 255, 255, 0.75)",
    };
    menu.appendChild(new MockElement("ctb-button"));
    body.appendChild(menu);

    syncElement(/** @type {any} */ (menu));
    assertSame(menu.children.length, 2);

    // Switch to a theme without backdrop-filter
    menu.stylesheetRules = {
        "backdrop-filter": "none",
        "background-color": "rgb(255, 255, 255)",
    };
    syncElement(/** @type {any} */ (menu));

    assertSame(menu.children.length, 1);
    assertSame(menu.getAttribute("data-backdrop-filter-polyfill-applied"), null);
    assertSame(menu.getAttribute("style"), null);
}

export function test_refreshScrollBounds_expands_and_shrinks_with_scrollable_content() {
    const { body } = setupMockDom();
    const sidebar = new MockElement("div");
    sidebar.stylesheetRules = {
        "backdrop-filter": "blur(19px)",
        "background-color": "rgba(0, 0, 0, 0.46)",
        "overflow-y": "auto",
    };
    sidebar.clientHeight = 200;
    sidebar.scrollHeight = 450;
    sidebar.appendChild(new MockElement("ul"));
    body.appendChild(sidebar);

    syncElement(/** @type {any} */ (sidebar));
    const helper = sidebar.children[1];
    assertSame(helper.style.getPropertyValue("height"), "450px");
    assertSame(helper.style.getPropertyValue("bottom"), "auto");

    // Viewport grows so content no longer overflows
    sidebar.clientHeight = 600;
    sidebar.scrollHeight = 600;
    refreshScrollBounds(/** @type {any} */ (sidebar));
    assertSame(helper.style.getPropertyValue("height"), "");
    assertSame(helper.style.getPropertyValue("bottom"), "");
}

export function test_relatchHelpersInSubtree_preserves_backdrop_filter_values() {
    const { body } = setupMockDom();
    const backdrop = new MockElement("div");
    backdrop.stylesheetRules = { "backdrop-filter": "blur(8px)" };
    const modalBox = new MockElement("div");
    modalBox.stylesheetRules = { "backdrop-filter": "blur(48px)" };
    modalBox.appendChild(new MockElement("ctb-button"));
    backdrop.appendChild(modalBox);
    body.appendChild(backdrop);

    scanAndSync(/** @type {any} */ (backdrop));
    relatchHelpersInSubtree(/** @type {any} */ (backdrop));

    const backdropHelper = backdrop.children[1];
    const boxHelper = modalBox.children[1];
    assertSame(backdropHelper.style.getPropertyValue("backdrop-filter"), "blur(8px)");
    assertSame(boxHelper.style.getPropertyValue("backdrop-filter"), "blur(48px)");
}

// @license-end
