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
import { escapeHtml, isModifiedClick } from '../utilities.js';

export function test_escapeHtml_handles_special_characters() {
    assertSame(escapeHtml('<div>'), '&lt;div&gt;');
    assertSame(escapeHtml('hello & world'), 'hello &amp; world');
    assertSame(escapeHtml('"test"'), '&quot;test&quot;');
    assertSame(escapeHtml('\'test\''), '&#039;test&#039;');
}

export function test_escapeHtml_handles_empty_or_null() {
    assertSame(escapeHtml(null), '');
    assertSame(escapeHtml(undefined), '');
    assertSame(escapeHtml(''), '');
}

export function test_isModifiedClick_returns_true_with_modifiers() {
    assert(isModifiedClick({ ctrlKey: true }));
    assert(isModifiedClick({ metaKey: true }));
    assert(isModifiedClick({ shiftKey: true }));
    assert(isModifiedClick({ altKey: true }));
}

export function test_isModifiedClick_returns_false_without_modifiers() {
    assert(!isModifiedClick({ ctrlKey: false, metaKey: false, shiftKey: false, altKey: false }));
}

// @license-end
