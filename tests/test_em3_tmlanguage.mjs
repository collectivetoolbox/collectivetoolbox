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
 * Standalone TextMate grammar conformance suite for `.vscode/stagel3-language/syntaxes/em3.tmLanguage.json`.
 *
 * Run with Node.js >= 22 (for ES2025 inline `(?i:...)` regex modifiers):
 *   node tests/test_em3_tmlanguage.mjs
 */

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const GRAMMAR_PATH = path.join(
  REPO_ROOT,
  '.vscode/stagel3-language/syntaxes/em3.tmLanguage.json',
);
const PACKAGE_JSON_PATH = path.join(REPO_ROOT, '.vscode/stagel3-language/package.json');

const grammar = JSON.parse(fs.readFileSync(GRAMMAR_PATH, 'utf8'));
const pkgJson = JSON.parse(fs.readFileSync(PACKAGE_JSON_PATH, 'utf8'));
assert.equal(grammar.scopeName, 'source.em3');
assert.ok(pkgJson.version, 'package.json must declare a version');

const regexCache = new Map();

/**
 * Compiles and caches a TextMate pattern as a global JS RegExp.
 * @param {string} pattern
 * @returns {RegExp}
 */
function compileRegex(pattern) {
  if (!regexCache.has(pattern)) {
    regexCache.set(pattern, new RegExp(pattern, 'g'));
  }
  return regexCache.get(pattern);
}

/**
 * Recursively validates that every `match`, `begin`, and `end` regex in the grammar compiles.
 * @param {unknown} node
 * @param {string} loc
 */
function validateGrammarNode(node, loc) {
  if (!node || typeof node !== 'object') return;
  for (const key of ['match', 'begin', 'end']) {
    if (typeof node[key] === 'string') {
      try {
        compileRegex(node[key]);
      } catch (err) {
        throw new Error(`Invalid ${key} regex at ${loc}: ${node[key]} -> ${err.message}`);
      }
    }
  }
  if (Array.isArray(node.patterns)) {
    node.patterns.forEach((child, idx) => validateGrammarNode(child, `${loc}.patterns[${idx}]`));
  }
  if (node.repository && typeof node.repository === 'object') {
    for (const [repoKey, repoVal] of Object.entries(node.repository)) {
      validateGrammarNode(repoVal, `${loc}.repository.${repoKey}`);
    }
  }
}

validateGrammarNode(grammar, 'root');

/**
 * Resolves `include` directives in a TextMate `patterns` array.
 * @param {Array<object>} patterns
 * @param {Set<string>} visited
 * @returns {Array<object>}
 */
function resolvePatterns(patterns, visited = new Set()) {
  const out = [];
  for (const rule of patterns || []) {
    if (rule.include) {
      if (rule.include.startsWith('#')) {
        const key = rule.include.slice(1);
        if (visited.has(key)) continue;
        const target = grammar.repository[key];
        assert.ok(target, `Missing repository entry: #${key}`);
        if (target.patterns && !target.match && !target.begin) {
          visited.add(key);
          out.push(...resolvePatterns(target.patterns, visited));
          visited.delete(key);
        } else {
          out.push(target);
        }
      } else if (rule.include === '$self') {
        out.push(...resolvePatterns(grammar.patterns, visited));
      }
    } else {
      out.push(rule);
    }
  }
  return out;
}

const resolvedCache = new WeakMap();

/**
 * Memoized wrapper around `resolvePatterns`.
 * @param {Array<object>} patterns
 * @returns {Array<object>}
 */
function getResolvedPatterns(patterns) {
  if (!patterns) return [];
  if (!resolvedCache.has(patterns)) {
    resolvedCache.set(patterns, resolvePatterns(patterns));
  }
  return resolvedCache.get(patterns);
}

/**
 * Finds the earliest matching rule (or `end` pattern) at or after `pos` on `line`.
 * @param {string} line
 * @param {number} pos
 * @param {Array<object>} rules
 * @param {object | null} endRule
 * @returns {object | null}
 */
function findNextMatch(line, pos, rules, endRule) {
  let best = null;
  if (endRule) {
    const re = compileRegex(endRule.end);
    re.lastIndex = pos;
    const m = re.exec(line);
    if (m) best = { type: 'end', index: m.index, match: m, rule: endRule };
  }
  for (const rule of rules) {
    const pat = rule.match ?? rule.begin;
    if (!pat) continue;
    const re = compileRegex(pat);
    re.lastIndex = pos;
    const m = re.exec(line);
    if (m && (!best || m.index < best.index)) {
      best = { type: rule.begin ? 'begin' : 'match', index: m.index, match: m, rule };
    }
  }
  return best;
}

/**
 * Tokenizes an in-memory EM3 source string using the TextMate state stack.
 * @param {string} sourceText
 * @returns {{ out: Array<object>, finalStack: Array<object> }}
 */
export function tokenizeText(sourceText) {
  const lines = sourceText.split(/\r?\n/);
  const stack = [{ name: grammar.scopeName, patterns: grammar.patterns, end: null, openLine: 0 }];
  const out = [];

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const tokens = [];
    let pos = 0;
    let safety = 0;

    while (pos <= line.length && safety++ < 2000) {
      const top = stack[stack.length - 1];
      const best = findNextMatch(line, pos, getResolvedPatterns(top.patterns), top.end ? top : null);
      const activeScope = stack.at(-1).contentName || stack.at(-1).name;

      if (!best) {
        if (pos < line.length) {
          tokens.push({ text: line.slice(pos), scope: activeScope });
        }
        break;
      }
      if (best.index > pos) {
        tokens.push({ text: line.slice(pos, best.index), scope: activeScope });
      }

      const full = best.match[0];
      if (best.type === 'match') {
        if (best.rule.captures && full.length > 0) {
          const caps = Object.entries(best.rule.captures)
            .filter(([k, v]) => best.match[Number(k)] !== undefined && v.name)
            .map(([k, v]) => `${best.match[Number(k)]}:${v.name}`);
          tokens.push({
            text: full,
            scope: best.rule.name ? `${best.rule.name}[${caps.join(' | ')}]` : caps.join(' | '),
          });
        } else if (full.length > 0) {
          tokens.push({ text: full, scope: best.rule.name || activeScope });
        }
        pos = best.index + Math.max(full.length, 1);
      } else if (best.type === 'begin') {
        const caps = best.rule.beginCaptures
          ? Object.entries(best.rule.beginCaptures)
              .filter(([k, v]) => best.match[Number(k)] !== undefined && v.name)
              .map(([k, v]) => `${best.match[Number(k)]}:${v.name}`)
          : [];
        if (full.length > 0) {
          tokens.push({ text: full, scope: `BEGIN(${best.rule.name})[${caps.join(' | ')}]` });
        }
        stack.push({ ...best.rule, openLine: i + 1, openText: full });
        pos = best.index + full.length + (full.length === 0 ? 1 : 0);
      } else {
        const popped = stack.pop();
        if (full.length > 0) {
          tokens.push({ text: full, scope: `END(${popped.name})` });
        }
        pos = best.index + full.length;
        if (full.length === 0 && stack.length > 1 && stack.at(-1).end === popped.end) {
          pos++;
        }
      }
    }
    out.push({
      lineNo: i + 1,
      line,
      tokens,
      stackNames: stack.flatMap((s) => [s.name, s.contentName].filter(Boolean)),
    });
  }

  return { out, finalStack: stack };
}

/**
 * Tokenizes an `.em3` file relative to `REPO_ROOT`.
 * @param {string} relPath
 * @returns {{ out: Array<object>, finalStack: Array<object> }}
 */
function tokenizeRepoFile(relPath) {
  return tokenizeText(fs.readFileSync(path.join(REPO_ROOT, relPath), 'utf8'));
}

const files = {
  input: tokenizeRepoFile('docs/em3/em3/input.em3'),
  speakable: tokenizeRepoFile('docs/em3/em3/speakable.em3'),
  enterprise: tokenizeRepoFile('docs/em3/em3/enterprise.em3'),
  streaming: tokenizeRepoFile('docs/em3/em3/streaming_resilience.em3'),
  math: tokenizeRepoFile('docs/em3/em3/math_and_proofs.em3'),
};

/**
 * Finds the first matching line in `fileKey`, skipping pure comment lines unless requested.
 * @param {keyof typeof files} fileKey
 * @param {string} substr
 * @param {boolean} allowComment
 * @returns {object}
 */
function findLine(fileKey, substr, allowComment = false) {
  const found = files[fileKey].out.find(
    (l) =>
      l.line.includes(substr) &&
      (allowComment || l.tokens.some((t) => !t.scope.includes('comment.'))),
  );
  assert.ok(found, `Could not find line containing ${JSON.stringify(substr)} in ${fileKey}`);
  return found;
}

/**
 * Asserts that `tokenText` on the line matching `substr` carries `expectedScopeSubstr`.
 * @param {keyof typeof files} fileKey
 * @param {string} substr
 * @param {string} tokenText
 * @param {string} expectedScopeSubstr
 */
function assertToken(fileKey, substr, tokenText, expectedScopeSubstr) {
  const allowComment =
    expectedScopeSubstr.includes('comment.') || expectedScopeSubstr.includes('escape.spelled');
  const line = findLine(fileKey, substr, allowComment);
  const tok = line.tokens.find(
    (t) =>
      t.text === tokenText ||
      (t.text.includes(tokenText) && t.scope.includes(expectedScopeSubstr)),
  );
  assert.ok(
    tok && tok.scope.includes(expectedScopeSubstr),
    `[${fileKey} L${line.lineNo}] Expected ${JSON.stringify(tokenText)} with scope ${JSON.stringify(expectedScopeSubstr)}, got: ${JSON.stringify(line.tokens)}`,
  );
}

// 1. Final stack balance & zero unhighlighted bare source.em3 leak tokens across all 4 sample files
assert.deepEqual(files.input.finalStack.map((s) => s.name), ['source.em3']);
assert.deepEqual(files.speakable.finalStack.map((s) => s.name), [
  'source.em3',
  'meta.header.speakable.em3',
]);
assert.deepEqual(files.enterprise.finalStack.map((s) => s.name), ['source.em3']);
assert.deepEqual(files.streaming.finalStack.map((s) => s.name), ['source.em3']);
assert.deepEqual(files.math.finalStack.map((s) => s.name), ['source.em3']);

for (const [key, parsed] of Object.entries(files)) {
  for (const l of parsed.out) {
    for (const t of l.tokens) {
      assert.ok(
        !(t.scope === 'source.em3' && t.text.trim().length > 0),
        `[${key} L${l.lineNo}] Unhighlighted bare source.em3 token: ${JSON.stringify(t.text)}`,
      );
    }
  }
}

// 2. @pin and @EM3Syntax(SpeakableOnly 3.0)
assertToken('speakable', '@pin(@l8590018002@)', '@pin(', 'keyword.control.directive.em3');
assertToken('speakable', '@pin(@l8590018002@)', '@l8590018002@', 'constant.numeric.dc.shorthand.em3');
assertToken('speakable', '@EM3Syntax(SpeakableOnly 3.0)', 'SpeakableOnly', 'constant.language.syntax-profile.em3');
assertToken('enterprise', '@pin(@l8590018002@)', '@pin(', 'keyword.control.directive.em3');
assertToken('streaming', '@pin(@l8590018002@)', '@pin(', 'keyword.control.directive.em3');
assertToken('math', '@pin(@l8590018002@)', '@pin(', 'keyword.control.directive.em3');
assertToken('math', 'forall (rat $x)', 'forall', 'keyword.control.contract.em3');
assertToken('math', 'exists (int $k)', 'exists', 'keyword.control.contract.em3');
assertToken('math', 'witness (int $k)', 'witness', 'keyword.control.contract.em3');
assertToken('math', '$q != 0_int ==>', '==>', 'keyword.operator.logical.em3');
assertToken('math', '~ring();', 'by', 'keyword.control.contract.em3');

// 3. Spoken comments (filedoc, docblock, comment, lit enddoc)
assertToken('speakable', 'standalone pure speakableonly', 'standalone pure speakableonly', 'comment.block.documentation.filedoc.em3');
assertToken('speakable', 'lit enddoc', 'lit enddoc', 'constant.character.escape.spelled.em3');
assertToken('speakable', 'detached spoken comment', 'detached spoken comment', 'comment.block.em3');
assertToken('speakable', 'nominal zero cost index brand', 'nominal zero cost index brand', 'comment.block.documentation.em3');

// 4. Templates |?>...<? and {!! ... !!} / {! ... }
assertToken('streaming', '|?>', '|?>', 'punctuation.section.embedded.begin.template.em3');
assertToken('enterprise', '|?>', '|?>', 'punctuation.section.embedded.begin.template.em3');
assertToken('input', '{!! $framedHello !!}', '{!!', 'punctuation.section.embedded.begin.em3');
assertToken('input', '{!! $framedHello !!}', '{!', 'punctuation.section.embedded.begin.em3');

// 5. Mode switches: --- ... ''', verb,-, verb,', `word, semword, codemode/shellmode
assertToken('input', 'doing,- see I you', 'doing,-', 'keyword.operator.mode-switch.em3');
assertToken('input', "echo,' bare-shell-from-speakable", "echo,'", 'keyword.operator.mode-switch.em3');
assertToken('input', '`see noun Alice `house', '`see', 'support.constant.vocabulary.em3');
assertToken('input', 'echo `well-wish', '`well-wish', 'support.constant.vocabulary.em3');
assertToken('speakable', 'semword well-wish', 'semword well-wish', 'support.constant.vocabulary.em3');
assertToken('speakable', 'spelled shellcmd', 'spelled shellcmd', 'keyword.control.mode.em3');
assertToken('speakable', 'charlie hotel oscar', 'charlie', 'constant.character.spelled.letter.em3');

// 6. Macros, pub mut fn, immu, conststack, halts, consume, scopush/scopop/expand
assertToken('input', '~repeatTwice {', '~repeatTwice', 'entity.name.function.macro.em3');
assertToken('input', '~sheet {', '~sheet', 'entity.name.function.macro.em3');
assertToken('input', 'pub mut fn bump', 'mut fn bump', 'keyword.declaration.function.em3');
assertToken('input', 'immu { txId: $id } = consume $tx', 'immu', 'keyword.declaration.em3');
assertToken('input', 'immu { txId: $id } = consume $tx', 'consume', 'keyword.control.em3');
assertToken('input', 'scopush {', 'scopush', 'keyword.control.metaprogramming.em3');
assertToken('input', 'scopop {', 'scopop', 'keyword.control.metaprogramming.em3');
assertToken('speakable', 'expand runtwice', 'expand', 'keyword.control.metaprogramming.em3');
assertToken('streaming', 'noalloc conststack halts', 'conststack', 'storage.modifier.em3');
assertToken('streaming', 'noalloc conststack halts', 'halts', 'storage.modifier.em3');

// 7. Operators: +=?, .=, :>?, >>, <-[...]>
assertToken('streaming', '&mut stats.recordsParsed +=? 1', '+=?', 'keyword.operator.assignment.compound.checked.em3');
assertToken('streaming', '$sixtyKiB .= $oneKiB', '.=', 'keyword.operator.assignment.compound.em3');
assertToken('input', 'let Node $abc = "abc" :>?;', ':>?', 'keyword.operator.node-persist.em3');
assertToken('input', '>> "audit.log"', '>>', 'keyword.operator.redirect.em3');
assertToken('streaming', '<-[|\\r\\n]>+', '<-[|\\r\\n]>', 'constant.other.character-class.regexp.em3');

// 8. Enterprise DSLs & multi-line use imports
assertToken('enterprise', 'decision CustomerDiscountRules', 'decision CustomerDiscountRules', 'keyword.declaration.decision.em3');
assertToken('enterprise', 'link CustomerEntityLink', 'link CustomerEntityLink', 'keyword.declaration.link.em3');
assertToken('enterprise', 'mapping ConfirmedMatch', 'mapping', 'keyword.declaration.em3');
assertToken('enterprise', 'return validate {', 'validate', 'keyword.control.report.em3');
assertToken('enterprise', 'explain {', 'explain', 'keyword.control.report.em3');
assertToken('streaming', 'collation Collation::Binary', 'collation', 'keyword.control.report.em3');
assertToken('streaming', 'FileReader, FileWriter, Path', 'FileReader', 'support.type.builtin.em3');
assertToken('enterprise', 'ConfirmedMatch, Evidence', 'ConfirmedMatch', 'entity.name.type.em3');

// 9. Spoken ident, multinoun, disi ... diyend, grammar ... do, test ... do
assertToken('speakable', 'ident customer label endident', 'ident', 'keyword.other.spelled.begin.em3');
assertToken('speakable', 'ident customer label endident', 'customer', 'variable.other.em3');
assertToken('speakable', 'multinoun ada lovelace lit par par', 'multinoun', 'storage.modifier.noun.em3');
assertToken('speakable', 'disi format six five eight diyend', 'disi format six five eight diyend', 'constant.numeric.dc.em3');
assertToken('speakable', 'grammar auditkvgrammar do', 'grammar auditkvgrammar do', 'keyword.declaration.grammar.em3');
assertToken('speakable', 'capvar pairs', 'capvar pairs', 'variable.other.capture.em3');
assertToken('speakable', 'matchvar str', 'matchvar', 'variable.language.special.em3');
assertToken('speakable', 'test speakableconformance do', 'test speakableconformance', 'keyword.declaration.test.em3');

// 10. t { ... } and reason { ... } keyword blocks
assertToken('input', 'label: t { Imp logout. }', 't {', 'keyword.control.t.em3');
assertToken('input', 'reason {', 'reason {', 'keyword.control.reason.em3');
assertToken('speakable', 't do', 't do', 'keyword.control.t.em3');
assertToken('speakable', 'reason do', 'reason do', 'keyword.control.reason.em3');

// 11. Scheme (begin ...) S-expression & unconditional (do ... end) balancing
assertToken('input', '(v/u32/schemeStyleDemo', 'v/u32/schemeStyleDemo', 'meta.function.verb.em3');
assertToken('input', '(begin', 'begin', 'keyword.control.em3');

// 12. Multi-line unquoted word string with interp ... endinterp & non-red `par` scopes
assertToken('speakable', 'interp addsu var total 0 par endinterp', 'interp', 'keyword.other.spelled.interpolation.begin.em3');
assertToken('speakable', 'interp addsu var total 0 par endinterp', 'addsu', 'support.function.builtin.em3');

for (const l of files.speakable.out) {
  for (const t of l.tokens) {
    if (t.text === 'par') {
      assert.ok(
        !l.stackNames.some((s) => s && s.startsWith('string.')) && !t.scope.startsWith('string.'),
        `[speakable L${l.lineNo}] par inherited string.* scope: stack=${JSON.stringify(l.stackNames)} scope=${t.scope}`,
      );
    }
  }
}

// 13. Regularized composed spatial & participant obliques
assertToken('speakable', 'away-from inside the house', 'away-from', 'keyword.control.semantic.em3');
assertToken('speakable', 'away-from inside the house', 'inside', 'keyword.control.semantic.em3');
assertToken('speakable', 'away-from inside the house', 'to', 'keyword.control.semantic.em3');
assertToken('speakable', 'away-from inside the house', 'left-of', 'keyword.control.semantic.em3');
assertToken('speakable', 'toward north via beside', 'toward', 'keyword.control.semantic.em3');
assertToken('speakable', 'toward north via beside', 'north', 'keyword.control.semantic.em3');
assertToken('speakable', 'toward north via beside', 'via', 'keyword.control.semantic.em3');
assertToken('speakable', 'toward north via beside', 'beside', 'keyword.control.semantic.em3');
assertToken('speakable', 'toward north via beside', 'without', 'keyword.control.semantic.em3');
assertToken('speakable', 'toward north via beside', 'despite', 'keyword.control.semantic.em3');

// 14. In-memory synthetic check: parenthesized (do ... end), f(do ... end, ...), and retired precomposed words
const synthetic = tokenizeText(`@EM3Syntax(Flexible 3.0)
immu u32 $a = (do
    immu u32 $x = 1;
    $x
end);
immu u32 $b = clampVal(do 5_u32 end, 0_u32, 10_u32);
speakable {
    did go noun Alice to exterior from-source the house in-role guide stop
    inward into
}
`);
assert.deepEqual(synthetic.finalStack.map((s) => s.name), ['source.em3']);
const doLine = synthetic.out.find((l) => l.line.includes('(do'));
assert.ok(doLine.tokens.some((t) => t.text === 'do' && t.scope.includes('meta.do-end-group.em3')));
const extLine = synthetic.out.find((l) => l.line.includes('to exterior'));
assert.ok(extLine.tokens.some((t) => t.text === 'exterior' && t.scope === 'keyword.control.semantic.em3'));
assert.ok(extLine.tokens.some((t) => t.text === 'from-source' && t.scope === 'keyword.control.semantic.em3'));
assert.ok(extLine.tokens.some((t) => t.text === 'in-role' && t.scope === 'keyword.control.semantic.em3'));
const retiredLine = synthetic.out.find((l) => l.line.includes('inward into'));
assert.ok(retiredLine.tokens.every((t) => t.scope !== 'keyword.control.semantic.em3'));

console.log('EM3 TextMate grammar test suite passed.');

// @license-end
