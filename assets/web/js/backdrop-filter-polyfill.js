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
 * Backdrop Filter Stacking Polyfill.
 *
 * Under the W3C Filter Effects Module Level 2 specification (enforced by Blink
 * and newer Firefox/WebRender), any element with a `backdrop-filter` forms an
 * isolated "Backdrop Root" surface. When an ancestor container has both a
 * semi-transparent background and `backdrop-filter`, descendant glass elements
 * (such as `<ctb-button>`, `<ctb-menu>`, `<input>`, or nested `.modal-box-glass`
 * dialogs) can only sample that ancestor's isolated offscreen surface rather
 * than the page backdrop behind it, causing double-composited opaque tints and
 * missing blurs.
 *
 * Moving container `backdrop-filter` and background styles onto an out-of-flow
 * `.backdrop-filter-helper` child (`z-index: -1` inside an `isolation: isolate`
 * stacking context) prevents the container itself from acting as a Backdrop
 * Root while leaving leaf glass elements untouched so their native `:hover`,
 * `:active`, Shadow DOM, and transition styles work natively.
 */

const HELPER_CLASS = "backdrop-filter-helper";
const POLYFILL_ATTR = "data-backdrop-filter-polyfill-applied";
const STYLE_ELEMENT_ID = "ctb-backdrop-filter-polyfill-styles";

/**
 * Void, replaced, and interactive leaf tags that never wrap nested
 * `backdrop-filter` elements and must keep native browser styling untouched.
 */
const EXCLUDED_TAGS = new Set([
    "A",
    "AUDIO",
    "BR",
    "BUTTON",
    "CANVAS",
    "CTB-BUTTON",
    "EMBED",
    "HR",
    "IFRAME",
    "IMG",
    "INPUT",
    "LABEL",
    "LINK",
    "META",
    "NOSCRIPT",
    "OBJECT",
    "OPTION",
    "PICTURE",
    "SCRIPT",
    "SELECT",
    "SOURCE",
    "STYLE",
    "SUMMARY",
    "SVG",
    "TEMPLATE",
    "TEXTAREA",
    "TRACK",
    "VIDEO",
    "WBR",
]);

/**
 * @typedef {{
 *   hadStyleAttr: boolean,
 *   backdropFilter: string,
 *   webkitBackdropFilter: string,
 *   backgroundColor: string,
 *   backgroundImage: string,
 * }} SavedInlineStyle
 */

/** @type {WeakMap<HTMLElement, SavedInlineStyle>} */
const savedStyles = new WeakMap();

/** @type {ResizeObserver | null} */
let scrollResizeObserver = null;

/**
 * Returns true if the current browser supports CSS `backdrop-filter`.
 *
 * @returns {boolean}
 */
function supportsBackdropFilter() {
    if (typeof window === "undefined" || typeof document === "undefined") {
        return false;
    }
    if (typeof CSS !== "undefined" && typeof CSS.supports === "function") {
        return (
            CSS.supports("backdrop-filter", "blur(1px)") ||
            CSS.supports("-webkit-backdrop-filter", "blur(1px)")
        );
    }
    return true;
}

/**
 * Injects the zero-specificity host positioning/isolation rule and helper layer
 * rule once into the document. Using `:where(...)` ensures author rules such as
 * `position: fixed`, `position: absolute`, or dynamic `.full-viewport` classes
 * always win without inline `position` or `z-index` overrides.
 *
 * @returns {void}
 */
function ensurePolyfillStyles() {
    if (document.getElementById(STYLE_ELEMENT_ID)) {
        return;
    }
    const styleEl = document.createElement("style");
    styleEl.id = STYLE_ELEMENT_ID;
    styleEl.textContent = `
:where([${POLYFILL_ATTR}]) {
    position: relative;
    isolation: isolate;
}
.${HELPER_CLASS} {
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
    border-radius: inherit;
    box-sizing: border-box;
}
`;
    const target = document.head || document.documentElement;
    if (target) {
        target.appendChild(styleEl);
    }
}

/**
 * Sets or removes an inline CSS property cleanly.
 *
 * @param {CSSStyleDeclaration} style
 * @param {string} prop
 * @param {string} value
 * @returns {void}
 */
function setOrRemoveProperty(style, prop, value) {
    if (value) {
        style.setProperty(prop, value);
    } else {
        style.removeProperty(prop);
    }
}

/**
 * Finds a direct `.backdrop-filter-helper` child of `el`, if any.
 *
 * @param {HTMLElement} el
 * @returns {HTMLDivElement | null}
 */
function getDirectHelper(el) {
    for (const child of el.children) {
        if (child instanceof HTMLDivElement && child.classList.contains(HELPER_CLASS)) {
            return child;
        }
    }
    return null;
}

/**
 * Returns true if `el` has at least one non-helper element child.
 * Containers without element children cannot enclose descendant `backdrop-filter`
 * elements, so leaving them untouched avoids unnecessary DOM work.
 *
 * @param {HTMLElement} el
 * @returns {boolean}
 */
function hasContentChildren(el) {
    for (const child of el.children) {
        if (!child.classList.contains(HELPER_CLASS)) {
            return true;
        }
    }
    return false;
}

/**
 * Checks whether `el` is an eligible container element for backdrop-filter
 * helper extraction.
 *
 * @param {HTMLElement} el
 * @returns {boolean}
 */
function isEligibleContainer(el) {
    if (
        el === document.documentElement ||
        el === document.body ||
        el.classList.contains(HELPER_CLASS)
    ) {
        return false;
    }
    if (EXCLUDED_TAGS.has(el.tagName.toUpperCase())) {
        return false;
    }
    if (el.closest("template, ctb-button")) {
        return false;
    }
    return true;
}

/**
 * Ensures the shared ResizeObserver for scrollable polyfilled containers exists.
 *
 * @returns {ResizeObserver | null}
 */
function getScrollResizeObserver() {
    if (!scrollResizeObserver && typeof ResizeObserver !== "undefined") {
        scrollResizeObserver = new ResizeObserver((entries) => {
            for (const entry of entries) {
                if (entry.target instanceof HTMLElement) {
                    refreshScrollBounds(entry.target);
                }
            }
        });
    }
    return scrollResizeObserver;
}

/**
 * Updates `.backdrop-filter-helper` dimensions on scrollable containers so the
 * backdrop layer covers the full scrollable range without scrolling out of view
 * or creating phantom scrollbars when content shrinks.
 *
 * @param {HTMLElement} el
 * @returns {void}
 */
export function refreshScrollBounds(el) {
    const helper = getDirectHelper(el);
    if (!helper) {
        return;
    }
    const style = window.getComputedStyle(el);
    const overflowX = style.overflowX;
    const overflowY = style.overflowY;
    const isScrollable =
        overflowX === "auto" ||
        overflowX === "scroll" ||
        overflowY === "auto" ||
        overflowY === "scroll";

    if (!isScrollable) {
        helper.style.removeProperty("width");
        helper.style.removeProperty("height");
        helper.style.removeProperty("right");
        helper.style.removeProperty("bottom");
        return;
    }

    // Collapse helper momentarily so it never inflates el.scrollWidth / el.scrollHeight
    helper.style.width = "0px";
    helper.style.height = "0px";
    helper.style.right = "auto";
    helper.style.bottom = "auto";

    const clientW = el.clientWidth;
    const scrollW = el.scrollWidth;
    const clientH = el.clientHeight;
    const scrollH = el.scrollHeight;

    if (scrollW > clientW) {
        helper.style.width = `${scrollW}px`;
        helper.style.right = "auto";
    } else {
        helper.style.removeProperty("width");
        helper.style.removeProperty("right");
    }

    if (scrollH > clientH) {
        helper.style.height = `${scrollH}px`;
        helper.style.bottom = "auto";
    } else {
        helper.style.removeProperty("height");
        helper.style.removeProperty("bottom");
    }
}

/**
 * Removes the polyfill helper and restores original inline styles on `el`.
 *
 * @param {HTMLElement} el
 * @param {boolean} [stylesAlreadyRestored=false]
 * @returns {void}
 */
function teardownElement(el, stylesAlreadyRestored = false) {
    const helper = getDirectHelper(el);
    if (helper) {
        helper.remove();
    }
    const saved = savedStyles.get(el);
    if (saved) {
        if (!stylesAlreadyRestored) {
            setOrRemoveProperty(el.style, "backdrop-filter", saved.backdropFilter);
            setOrRemoveProperty(el.style, "-webkit-backdrop-filter", saved.webkitBackdropFilter);
            setOrRemoveProperty(el.style, "background-color", saved.backgroundColor);
            setOrRemoveProperty(el.style, "background-image", saved.backgroundImage);
        }
        if (!saved.hadStyleAttr && el.getAttribute("style") === "") {
            el.removeAttribute("style");
        }
        savedStyles.delete(el);
    }
    el.removeAttribute(POLYFILL_ATTR);
    if (scrollResizeObserver) {
        scrollResizeObserver.unobserve(el);
    }
}

/**
 * Synchronizes `backdrop-filter` and background styling from a container
 * element to its `.backdrop-filter-helper` child element.
 *
 * @param {HTMLElement} el
 * @returns {void}
 */
export function syncElement(el) {
    const existingSaved = savedStyles.get(el);
    const existingHelper = getDirectHelper(el);

    if (!isEligibleContainer(el) || !hasContentChildren(el)) {
        if (existingSaved || existingHelper) {
            teardownElement(el);
        }
        return;
    }

    ensurePolyfillStyles();

    const prevTransition = el.style.getPropertyValue("transition");
    const prevTransitionPriority = el.style.getPropertyPriority("transition");

    if (existingSaved) {
        // Suppress CSS transitions while lifting inline overrides so getComputedStyle
        // reads the target stylesheet colors rather than a t=0 transition frame.
        el.style.setProperty("transition", "none");
        setOrRemoveProperty(el.style, "backdrop-filter", existingSaved.backdropFilter);
        setOrRemoveProperty(el.style, "-webkit-backdrop-filter", existingSaved.webkitBackdropFilter);
        setOrRemoveProperty(el.style, "background-color", existingSaved.backgroundColor);
        setOrRemoveProperty(el.style, "background-image", existingSaved.backgroundImage);
    }

    const computed = window.getComputedStyle(el);
    const rawBackdrop = computed.getPropertyValue("backdrop-filter");
    const rawWebkitBackdrop = computed.getPropertyValue("-webkit-backdrop-filter");
    const activeBackdrop =
        rawBackdrop && rawBackdrop !== "none"
            ? rawBackdrop
            : rawWebkitBackdrop && rawWebkitBackdrop !== "none"
              ? rawWebkitBackdrop
              : "";

    if (!activeBackdrop) {
        if (existingSaved) {
            if (prevTransition) {
                el.style.setProperty("transition", prevTransition, prevTransitionPriority);
            } else {
                el.style.removeProperty("transition");
            }
            teardownElement(el, true);
        } else if (existingHelper) {
            teardownElement(el, false);
        }
        return;
    }

    if (!existingSaved) {
        savedStyles.set(el, {
            hadStyleAttr: el.hasAttribute("style"),
            backdropFilter: el.style.getPropertyValue("backdrop-filter"),
            webkitBackdropFilter: el.style.getPropertyValue("-webkit-backdrop-filter"),
            backgroundColor: el.style.getPropertyValue("background-color"),
            backgroundImage: el.style.getPropertyValue("background-image"),
        });
    }

    const bgColor = computed.backgroundColor;
    const bgImage = computed.backgroundImage;
    const bgPosition = computed.backgroundPosition;
    const bgSize = computed.backgroundSize;
    const bgRepeat = computed.backgroundRepeat;
    const bgOrigin = computed.backgroundOrigin;
    const bgClip = computed.backgroundClip;
    const bgAttachment = computed.backgroundAttachment;
    const bgBlendMode = computed.backgroundBlendMode;

    let helper = existingHelper;
    if (!helper) {
        helper = document.createElement("div");
        helper.className = HELPER_CLASS;
        helper.setAttribute("aria-hidden", "true");
        // Append at end so el.firstElementChild and :first-child selectors remain intact;
        // z-index: -1 inside isolation: isolate still paints behind all children.
        el.appendChild(helper);
    }

    helper.style.setProperty("backdrop-filter", activeBackdrop);
    helper.style.setProperty(
        "-webkit-backdrop-filter",
        rawWebkitBackdrop && rawWebkitBackdrop !== "none" ? rawWebkitBackdrop : activeBackdrop
    );
    helper.style.backgroundColor = bgColor;
    helper.style.backgroundImage = bgImage;
    helper.style.backgroundPosition = bgPosition;
    helper.style.backgroundSize = bgSize;
    helper.style.backgroundRepeat = bgRepeat;
    helper.style.backgroundOrigin = bgOrigin;
    helper.style.backgroundClip = bgClip;
    helper.style.backgroundAttachment = bgAttachment;
    helper.style.backgroundBlendMode = bgBlendMode;

    el.setAttribute(POLYFILL_ATTR, "true");
    el.style.setProperty("backdrop-filter", "none");
    el.style.setProperty("-webkit-backdrop-filter", "none");
    el.style.setProperty("background-color", "transparent");
    el.style.setProperty("background-image", "none");

    if (existingSaved) {
        if (prevTransition) {
            el.style.setProperty("transition", prevTransition, prevTransitionPriority);
        } else {
            el.style.removeProperty("transition");
        }
    }

    refreshScrollBounds(el);
    const ro = getScrollResizeObserver();
    if (ro) {
        ro.observe(el);
    }
}

/**
 * Scans `root` and all of its descendants to synchronize their backdrop-filter
 * helper elements.
 *
 * @param {HTMLElement} root
 * @returns {void}
 */
export function scanAndSync(root) {
    if (!supportsBackdropFilter()) {
        return;
    }

    syncElement(root);
    const descendants = root.querySelectorAll("*");
    for (const node of descendants) {
        if (node instanceof HTMLElement) {
            syncElement(node);
        }
    }
}

/**
 * Refreshes scrollable helper bounds on any polyfilled ancestors of `node`.
 *
 * @param {Node | null} node
 * @returns {void}
 */
function refreshAncestorScrollBounds(node) {
    let curr = node instanceof HTMLElement ? node : node ? node.parentElement : null;
    while (curr) {
        if (curr.hasAttribute(POLYFILL_ATTR)) {
            refreshScrollBounds(curr);
        }
        curr = curr.parentElement;
    }
}

const bodyObserverConfig = {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["class", "style", "theme", "open"],
};

const rootObserverConfig = {
    attributes: true,
    attributeFilter: ["class", "style", "data-ctb-ui-theme"],
};

/** @type {MutationObserver | null} */
let bodyObserver = null;

/** @type {MutationObserver | null} */
let rootObserver = null;

/**
 * Runs `fn` with DOM mutation observers paused so internal style/helper writes
 * do not trigger recursive mutation callbacks.
 *
 * @param {() => void} fn
 * @returns {void}
 */
function withPausedObservers(fn) {
    if (bodyObserver) {
        bodyObserver.disconnect();
    }
    if (rootObserver) {
        rootObserver.disconnect();
    }
    try {
        fn();
    } finally {
        if (bodyObserver && document.body) {
            bodyObserver.observe(document.body, bodyObserverConfig);
        }
        if (rootObserver && document.documentElement) {
            rootObserver.observe(document.documentElement, rootObserverConfig);
        }
    }
}

/**
 * Initializes DOM, theme, and color-scheme observers for automatic polyfill
 * synchronization across SPA navigations, modals, and theme switches.
 *
 * @returns {void}
 */
function initBackdropFilterPolyfill() {
    if (!supportsBackdropFilter() || !document.body) {
        return;
    }

    bodyObserver = new MutationObserver((mutations) => {
        withPausedObservers(() => {
            /** @type {Set<HTMLElement>} */
            const elementsToCheck = new Set();
            /** @type {Set<Node>} */
            const scrollAncestorsToCheck = new Set();

            for (const mutation of mutations) {
                if (mutation.type === "childList") {
                    if (mutation.target instanceof HTMLElement) {
                        elementsToCheck.add(mutation.target);
                        scrollAncestorsToCheck.add(mutation.target);
                    }
                    for (const added of mutation.addedNodes) {
                        if (added instanceof HTMLElement) {
                            elementsToCheck.add(added);
                            const descendants = added.querySelectorAll("*");
                            for (const desc of descendants) {
                                if (desc instanceof HTMLElement) {
                                    elementsToCheck.add(desc);
                                }
                            }
                        }
                    }
                } else if (
                    mutation.type === "attributes" &&
                    mutation.target instanceof HTMLElement
                ) {
                    const target = mutation.target;
                    if (!target.classList.contains(HELPER_CLASS)) {
                        elementsToCheck.add(target);
                        scrollAncestorsToCheck.add(target);
                    }
                }
            }

            for (const el of elementsToCheck) {
                if (el.isConnected) {
                    syncElement(el);
                }
            }
            for (const node of scrollAncestorsToCheck) {
                refreshAncestorScrollBounds(node);
            }
        });
    });

    rootObserver = new MutationObserver(() => {
        if (!document.body) return;
        withPausedObservers(() => {
            scanAndSync(document.body);
        });
    });

    withPausedObservers(() => {
        scanAndSync(document.body);
    });

    // Re-sync resolved light-dark(...) colors when color-scheme radio inputs or OS preference change
    document.addEventListener("change", (event) => {
        const target = event.target;
        if (
            target instanceof HTMLInputElement &&
            (target.name === "color-theme-setting" || target.name === "btn-theme-setting")
        ) {
            requestAnimationFrame(() => {
                if (!document.body) return;
                withPausedObservers(() => {
                    scanAndSync(document.body);
                });
            });
        }
    });

    if (typeof window.matchMedia === "function") {
        const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");
        if (typeof darkQuery.addEventListener === "function") {
            darkQuery.addEventListener("change", () => {
                if (!document.body) return;
                withPausedObservers(() => {
                    scanAndSync(document.body);
                });
            });
        }
    }
}

if (typeof document !== "undefined") {
    if (document.readyState === "loading") {
        document.addEventListener("DOMContentLoaded", initBackdropFilterPolyfill);
    } else {
        initBackdropFilterPolyfill();
    }
}

// @license-end
