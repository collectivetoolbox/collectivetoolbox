// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Token-stream pass driver and fixture parity tests for StageL multi-target code generation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub fn codegen(
    tokens_input: &[u8],
    target_lang: &str,
    debug_build: bool,
    typecheck_build: bool,
) -> Result<Vec<u8>> {
    if target_lang == "parsed" {
        return Ok(tokens_input.to_vec());
    }

    if target_lang != "js" && target_lang != "bash" {
        bail!("Target language {target_lang} is not supported");
    }

    let input_str = std::str::from_utf8(tokens_input)?;
    let lines: Vec<&str> = input_str.lines().collect();
    let mut tokens = Vec::new();
    for chunk in lines.chunks_exact(3) {
        tokens.push(Token {
            pos: chunk.first().context("Missing pos")?.to_string(),
            typ: chunk.get(1).context("Missing typ")?.to_string(),
            content: chunk.get(2).context("Missing content")?.to_string(),
        });
    }

    let mut loop_found = true;
    while loop_found {
        loop_found = false;
        for i in 0..tokens.len() {
            if tokens.get(i).map(|t| t.typ.as_str()) == Some("loop-block") {
                if i >= 1 && i.saturating_add(4) < tokens.len() {
                    let loop_src = tokens
                        .get(i.saturating_sub(1))
                        .context("Missing loop_src")?
                        .clone();
                    let loop_oper_pos =
                        tokens.get(i).context("Missing loop_oper")?.pos.clone();
                    let loop_idx = tokens
                        .get(i.saturating_add(1))
                        .context("Missing loop_idx")?
                        .clone();
                    let loop_elem = tokens
                        .get(i.saturating_add(2))
                        .context("Missing loop_elem")?
                        .clone();
                    let loop_newline = tokens
                        .get(i.saturating_add(3))
                        .context("Missing loop_newline")?
                        .clone();
                    let loop_indent = tokens
                        .get(i.saturating_add(4))
                        .context("Missing loop_indent")?
                        .clone();

                    if loop_idx.typ != "ident-n" {
                        bail!("Loop index identifier must be an integer.");
                    }

                    let parts: Vec<&str> = loop_indent.pos.split(':').collect();
                    // Reason for fallback: unparseable position suffix string defaults indent level to 0
                    let indent_level = parts
                        .last()
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0);
                    let next_indent = indent_level.saturating_add(1);

                    let replace_suffix =
                        |pos: &str, new_ind: usize| -> Result<String> {
                            if let Some(idx) = pos.rfind(':') {
                                Ok(format!(
                                    "{}:{}",
                                    pos.get(..idx)
                                        .context("Invalid pos prefix")?,
                                    new_ind
                                ))
                            } else {
                                Ok(pos.to_string())
                            }
                        };

                    let loop_elem_pos_indented =
                        replace_suffix(&loop_elem.pos, next_indent)?;
                    let loop_idx_pos_indented =
                        replace_suffix(&loop_idx.pos, next_indent)?;

                    let replacement = vec![
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "command".to_string(),
                            content: "new".to_string(),
                        },
                        Token {
                            pos: loop_idx.pos.clone(),
                            typ: "ident-n".to_string(),
                            content: loop_idx.content.clone(),
                        },
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "newline".to_string(),
                            content: String::new(),
                        },
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "command".to_string(),
                            content: "new".to_string(),
                        },
                        Token {
                            pos: loop_elem.pos.clone(),
                            typ: loop_elem.typ.clone(),
                            content: loop_elem.content.clone(),
                        },
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "newline".to_string(),
                            content: String::new(),
                        },
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "command".to_string(),
                            content: "while".to_string(),
                        },
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "command".to_string(),
                            content: "lt".to_string(),
                        },
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "ident-n".to_string(),
                            content: loop_idx.content.clone(),
                        },
                        Token {
                            pos: loop_oper_pos.clone(),
                            typ: "command".to_string(),
                            content: "count".to_string(),
                        },
                        Token {
                            pos: loop_src.pos.clone(),
                            typ: loop_src.typ.clone(),
                            content: loop_src.content.clone(),
                        },
                        Token {
                            pos: loop_newline.pos.clone(),
                            typ: "newline".to_string(),
                            content: String::new(),
                        },
                        Token {
                            pos: loop_indent.pos.clone(),
                            typ: "indent".to_string(),
                            content: String::new(),
                        },
                        Token {
                            pos: loop_elem_pos_indented.clone(),
                            typ: "command".to_string(),
                            content: "set".to_string(),
                        },
                        Token {
                            pos: loop_elem_pos_indented.clone(),
                            typ: loop_elem.typ.clone(),
                            content: loop_elem.content.clone(),
                        },
                        Token {
                            pos: loop_elem_pos_indented.clone(),
                            typ: "command".to_string(),
                            content: "get".to_string(),
                        },
                        Token {
                            pos: loop_elem_pos_indented.clone(),
                            typ: loop_src.typ.clone(),
                            content: loop_src.content.clone(),
                        },
                        Token {
                            pos: loop_elem_pos_indented.clone(),
                            typ: "ident-n".to_string(),
                            content: loop_idx.content.clone(),
                        },
                        Token {
                            pos: loop_elem_pos_indented.clone(),
                            typ: "newline".to_string(),
                            content: String::new(),
                        },
                        Token {
                            pos: loop_idx_pos_indented.clone(),
                            typ: "command".to_string(),
                            content: "set".to_string(),
                        },
                        Token {
                            pos: loop_idx_pos_indented.clone(),
                            typ: "ident-n".to_string(),
                            content: loop_idx.content.clone(),
                        },
                        Token {
                            pos: loop_idx_pos_indented.clone(),
                            typ: "command".to_string(),
                            content: "inc".to_string(),
                        },
                        Token {
                            pos: loop_idx_pos_indented.clone(),
                            typ: "ident-n".to_string(),
                            content: loop_idx.content.clone(),
                        },
                        Token {
                            pos: loop_idx_pos_indented.clone(),
                            typ: "newline".to_string(),
                            content: String::new(),
                        },
                    ];

                    let start_idx = i.saturating_sub(1);
                    let end_idx = i.saturating_add(4);
                    tokens.splice(start_idx..=end_idx, replacement);
                    loop_found = true;
                    break;
                }
            }
        }
    }

    let mut codegen_last_known_arglist_count = 0;
    let mut codegen_routine_type = String::new();
    let mut codegen_routine_name = String::new();
    let mut codegen_invocation_level = 0;
    let mut codegen_arg_list: Vec<(String, String)> = Vec::new();
    let mut codegen_new_line = true;
    let mut codegen_newline_looking_for_spaces = true;
    let mut codegen_test_indent_deferred = false;
    let mut codegen_array_literal = String::new();
    let mut state_stack = vec!["root".to_string(), "code".to_string()];
    let mut block_stack = vec![("root".to_string(), String::new())];
    let mut test_parameter_found = false;
    let mut filename = String::new();
    let mut output = String::new();

    let mut j = 0;
    while j < tokens.len() {
        let current_token = tokens.get(j).context("Missing current token")?;
        let next_token_content = tokens
            .get(j.saturating_add(1))
            // Reason for fallback: out of bounds lookahead token index defaults next token content string to empty
            .map_or("", |t| t.content.as_str());
        let mut token_lookahead = tokens
            .get(j.saturating_add(1))
            .map(|t| t.typ.clone())
            // Reason for fallback: out of bounds lookahead token index defaults next token type string to empty
            .unwrap_or_default();

        let mut codegen_indent = current_token
            .pos
            .split(':')
            .next_back()
            .and_then(|s| s.parse::<usize>().ok())
            // Reason for fallback: unparseable position suffix string defaults token indent level to 0
            .unwrap_or(0);

        if current_token.typ == "filename" {
            filename.clone_from(&current_token.content);
        } else if current_token.typ == "comment"
            && state_stack.last().map(String::as_str) != Some("arglist")
            && !state_stack
                .last()
                .is_some_and(|s| s.starts_with("literal-a"))
        {
            codegen_comment(
                target_lang,
                &ascii_dec_list_to_text(&current_token.content),
                codegen_indent,
                &mut output,
                &mut codegen_new_line,
                &mut codegen_newline_looking_for_spaces,
            )?;
        } else if current_token.typ == "literal-ab-start" {
            codegen_array_literal.push_str(&codegen_start_array(
                target_lang,
                &state_stack,
                &block_stack,
                "b",
            ));
            state_stack.push("literal-ab".to_string());
        } else if current_token.typ == "literal-an-start" {
            codegen_array_literal.push_str(&codegen_start_array(
                target_lang,
                &state_stack,
                &block_stack,
                "n",
            ));
            state_stack.push("literal-an".to_string());
        } else if current_token.typ == "literal-as-start" {
            codegen_array_literal.push_str(&codegen_start_array(
                target_lang,
                &state_stack,
                &block_stack,
                "s",
            ));
            state_stack.push("literal-as".to_string());
        } else {
            // Reason for fallback: empty state stack defaults current state string to empty
            let current_state = state_stack.last().cloned().unwrap_or_default();
            match current_state.as_str() {
                "literal-ab" => match current_token.typ.as_str() {
                    "literal-ab-end" => {
                        codegen_array_literal.push_str(&codegen_end_array(
                            target_lang,
                            &state_stack,
                            &block_stack,
                        ));
                        state_stack.pop();
                        j = j.saturating_sub(1);
                    }
                    "literal-b" => {
                        let mut lit = String::new();
                        codegen_literal(
                            target_lang,
                            &current_token.typ,
                            &current_token.content,
                            &mut lit,
                            &mut false,
                            &mut false,
                        )?;
                        codegen_array_literal.push_str(&lit);
                        if tokens.get(j.saturating_add(1)).is_some_and(|t| {
                            t.typ == "literal-b" || t.typ == "ident-b"
                        }) {
                            codegen_array_literal.push_str(
                                &codegen_array_entry_delimiter(
                                    target_lang,
                                    false,
                                ),
                            );
                        }
                    }
                    "ident-b" => {
                        let mut lit = String::new();
                        codegen_reference(
                            target_lang,
                            false,
                            &current_token.typ,
                            &current_token.content,
                            &mut lit,
                            &mut false,
                            &mut false,
                        )?;
                        codegen_array_literal.push_str(&lit);
                        if tokens.get(j.saturating_add(1)).is_some_and(|t| {
                            t.typ == "literal-b" || t.typ == "ident-b"
                        }) {
                            codegen_array_literal.push_str(
                                &codegen_array_entry_delimiter(
                                    target_lang,
                                    false,
                                ),
                            );
                        }
                    }
                    "newline" => {
                        codegen_array_literal.push_str(
                            &codegen_array_entry_delimiter(target_lang, true),
                        );
                        codegen_array_literal.push('\n');
                        for _ in 0..codegen_indent {
                            codegen_array_literal.push_str("    ");
                        }
                    }
                    _ => bail!(
                        "Unexpected token {} in array of booleans.",
                        current_token.typ
                    ),
                },
                "literal-an" => match current_token.typ.as_str() {
                    "literal-an-end" => {
                        codegen_array_literal.push_str(&codegen_end_array(
                            target_lang,
                            &state_stack,
                            &block_stack,
                        ));
                        state_stack.pop();
                        j = j.saturating_sub(1);
                    }
                    "literal-n" => {
                        let mut lit = String::new();
                        codegen_literal(
                            target_lang,
                            &current_token.typ,
                            &current_token.content,
                            &mut lit,
                            &mut false,
                            &mut false,
                        )?;
                        codegen_array_literal.push_str(&lit);
                        if tokens.get(j.saturating_add(1)).is_some_and(|t| {
                            t.typ == "literal-n" || t.typ == "ident-n"
                        }) {
                            codegen_array_literal.push_str(
                                &codegen_array_entry_delimiter(
                                    target_lang,
                                    false,
                                ),
                            );
                        }
                    }
                    "ident-n" => {
                        let mut lit = String::new();
                        codegen_reference(
                            target_lang,
                            false,
                            &current_token.typ,
                            &current_token.content,
                            &mut lit,
                            &mut false,
                            &mut false,
                        )?;
                        codegen_array_literal.push_str(&lit);
                        if tokens.get(j.saturating_add(1)).is_some_and(|t| {
                            t.typ == "literal-n" || t.typ == "ident-n"
                        }) {
                            codegen_array_literal.push_str(
                                &codegen_array_entry_delimiter(
                                    target_lang,
                                    false,
                                ),
                            );
                        }
                    }
                    "newline" => {
                        codegen_array_literal.push_str(
                            &codegen_array_entry_delimiter(target_lang, true),
                        );
                        codegen_array_literal.push('\n');
                        for _ in 0..codegen_indent {
                            codegen_array_literal.push_str("    ");
                        }
                    }
                    _ => bail!(
                        "Unexpected token {} in array of numbers.",
                        current_token.typ
                    ),
                },
                "literal-as" => match current_token.typ.as_str() {
                    "literal-as-end" => {
                        codegen_array_literal.push_str(&codegen_end_array(
                            target_lang,
                            &state_stack,
                            &block_stack,
                        ));
                        state_stack.pop();
                        j = j.saturating_sub(1);
                    }
                    "literal-s" => {
                        let mut lit = String::new();
                        codegen_literal(
                            target_lang,
                            &current_token.typ,
                            &current_token.content,
                            &mut lit,
                            &mut false,
                            &mut false,
                        )?;
                        codegen_array_literal.push_str(&lit);
                        if tokens.get(j.saturating_add(1)).is_some_and(|t| {
                            t.typ == "literal-s" || t.typ == "ident-s"
                        }) {
                            codegen_array_literal.push_str(
                                &codegen_array_entry_delimiter(
                                    target_lang,
                                    false,
                                ),
                            );
                        }
                    }
                    "ident-s" => {
                        let mut lit = String::new();
                        codegen_reference(
                            target_lang,
                            false,
                            &current_token.typ,
                            &current_token.content,
                            &mut lit,
                            &mut false,
                            &mut false,
                        )?;
                        codegen_array_literal.push_str(&lit);
                        if tokens.get(j.saturating_add(1)).is_some_and(|t| {
                            t.typ == "literal-s" || t.typ == "ident-s"
                        }) {
                            codegen_array_literal.push_str(
                                &codegen_array_entry_delimiter(
                                    target_lang,
                                    false,
                                ),
                            );
                        }
                    }
                    "newline" => {
                        codegen_array_literal.push_str(
                            &codegen_array_entry_delimiter(target_lang, true),
                        );
                        codegen_array_literal.push('\n');
                        for _ in 0..codegen_indent {
                            codegen_array_literal.push_str("    ");
                        }
                    }
                    _ => bail!(
                        "Unexpected token {} in array of strings.",
                        current_token.typ
                    ),
                },
                "code" => match current_token.typ.as_str() {
                    "start-document" => {}
                    "end-document" => {
                        state_stack.pop();
                        j = j.saturating_sub(1);
                    }
                    "indent" => {
                        codegen_indent_action(
                            target_lang,
                            codegen_indent,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        state_stack.push("code".to_string());
                        block_stack
                            .push(("plain-block".to_string(), String::new()));
                    }
                    "dedent" => {
                        if let Some(last_block) = block_stack.last() {
                            if last_block.0 == "ident-r-v" {
                                codegen_routine_definition_pre_end(
                                    target_lang,
                                    &last_block.0,
                                    debug_build,
                                    codegen_indent,
                                    &mut output,
                                    &mut codegen_new_line,
                                    &mut codegen_newline_looking_for_spaces,
                                )?;
                            }
                        }
                        codegen_dedent_action(
                            target_lang,
                            codegen_indent,
                            &block_stack,
                            next_token_content,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        state_stack.pop();
                        block_stack_remove_last(&mut block_stack)?;
                        if block_stack
                            .last()
                            .is_some_and(|b| b.0.starts_with("test-body-"))
                        {
                            block_stack_remove_last(&mut block_stack)?;
                        }
                    }
                    typ if typ.starts_with("ident-r-") => {
                        codegen_routine_name =
                            ascii_dec_list_to_text(&current_token.content);
                        if j >= 1
                            && tokens.get(j.saturating_sub(1)).is_some_and(
                                |t| {
                                    t.typ != "start-document"
                                        && t.typ != "filename"
                                },
                            )
                        {
                            codegen_output(
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                                "\n",
                            );
                        }
                        codegen_routine_type = current_token.typ.clone();
                        state_stack.push("routine-definition".to_string());
                        block_stack.push((
                            current_token.typ.clone(),
                            current_token.content.clone(),
                        ));
                    }
                    "command" => {
                        codegen_routine_name = current_token.content.clone();
                        match current_token.content.as_str() {
                            "if" | "elif" | "else" | "while" => {
                                if current_token.content == "else" {
                                    block_stack.push((
                                        format!(
                                            "test-body-{}",
                                            current_token.content
                                        ),
                                        String::new(),
                                    ));
                                    codegen_command_invocation_start(
                                        target_lang,
                                        &mut codegen_routine_name,
                                        &mut codegen_routine_type,
                                        &mut codegen_arg_list,
                                        &block_stack,
                                        &state_stack,
                                        typecheck_build,
                                        codegen_indent,
                                        &mut codegen_invocation_level,
                                        &mut token_lookahead,
                                        debug_build,
                                        &mut output,
                                        &mut codegen_new_line,
                                        &mut codegen_newline_looking_for_spaces,
                                    )?;
                                } else {
                                    state_stack.push("test".to_string());
                                    block_stack.push((
                                        format!(
                                            "test-body-{}",
                                            current_token.content
                                        ),
                                        String::new(),
                                    ));
                                    block_stack.push((
                                        "test".to_string(),
                                        current_token.content.clone(),
                                    ));
                                    codegen_command_invocation_start(
                                        target_lang,
                                        &mut codegen_routine_name,
                                        &mut codegen_routine_type,
                                        &mut codegen_arg_list,
                                        &block_stack,
                                        &state_stack,
                                        typecheck_build,
                                        codegen_indent,
                                        &mut codegen_invocation_level,
                                        &mut token_lookahead,
                                        debug_build,
                                        &mut output,
                                        &mut codegen_new_line,
                                        &mut codegen_newline_looking_for_spaces,
                                    )?;
                                }
                            }
                            "new" | "set" => {
                                state_stack.push("arglist".to_string());
                                block_stack.push((
                                    "command".to_string(),
                                    current_token.content.clone(),
                                ));
                                state_stack.push(
                                    "identifier-command-argument-accumulation"
                                        .to_string(),
                                );
                            }
                            "return" => {
                                state_stack.push("oneshot-command".to_string());
                            }
                            _ => {
                                state_stack.push("arglist".to_string());
                                block_stack.push((
                                    "command".to_string(),
                                    current_token.content.clone(),
                                ));
                                codegen_command_invocation_start(
                                    target_lang,
                                    &mut codegen_routine_name,
                                    &mut codegen_routine_type,
                                    &mut codegen_arg_list,
                                    &block_stack,
                                    &state_stack,
                                    typecheck_build,
                                    codegen_indent,
                                    &mut codegen_invocation_level,
                                    &mut token_lookahead,
                                    debug_build,
                                    &mut output,
                                    &mut codegen_new_line,
                                    &mut codegen_newline_looking_for_spaces,
                                )?;
                            }
                        }
                    }
                    "newline" => {}
                    _ => bail!(
                        "A {}, {}, isn't allowed here, in {} {}.",
                        current_token.typ,
                        current_token.content,
                        // Reason for fallback: empty block stack defaults grandparent or parent block type string to empty
                        block_stack
                            .get(block_stack.len().saturating_sub(2))
                            .map_or("", |x| x.0.as_str()),
                        // Reason for fallback: empty block stack defaults grandparent or parent block type string to empty
                        block_stack.last().map_or("", |x| x.0.as_str())
                    ),
                },
                "oneshot-command" => {
                    let is_arr_end = current_token.typ.starts_with("literal-a")
                        && current_token.typ.ends_with("-end");
                    if is_arr_end {
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            codegen_array_literal.clone(),
                        ));
                        codegen_array_literal = String::new();
                    } else if current_token.typ.starts_with("literal-") {
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            current_token.content.clone(),
                        ));
                    } else if current_token.typ.starts_with("ident-") {
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            ascii_dec_list_to_text(&current_token.content),
                        ));
                    } else {
                        codegen_command_invocation_start(
                            target_lang,
                            &mut codegen_routine_name,
                            &mut codegen_routine_type,
                            &mut codegen_arg_list,
                            &block_stack,
                            &state_stack,
                            typecheck_build,
                            codegen_indent,
                            &mut codegen_invocation_level,
                            &mut token_lookahead,
                            debug_build,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        state_stack.pop();
                        j = j.saturating_sub(1);
                    }
                }
                "identifier-command-argument-accumulation" => {
                    if current_token.typ.starts_with("ident-") {
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            ascii_dec_list_to_text(&current_token.content),
                        ));
                        state_stack.pop();
                        token_lookahead = tokens
                            .get(j.saturating_add(1))
                            .map(|t| t.typ.clone())
                            // Reason for fallback: out of bounds lookahead token index defaults token type string to empty
                            .unwrap_or_default();
                        codegen_command_invocation_start(
                            target_lang,
                            &mut codegen_routine_name,
                            &mut codegen_routine_type,
                            &mut codegen_arg_list,
                            &block_stack,
                            &state_stack,
                            typecheck_build,
                            codegen_indent,
                            &mut codegen_invocation_level,
                            &mut token_lookahead,
                            debug_build,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                    } else {
                        bail!(
                            "A {} {} wants an identifier here, not a {}.",
                            // Reason for fallback: empty block stack defaults grandparent or parent block type string to empty
                            block_stack
                                .get(block_stack.len().saturating_sub(2))
                                .map_or("", |x| x.0.as_str()),
                            // Reason for fallback: empty block stack defaults grandparent or parent block type string to empty
                            block_stack.last().map_or("", |x| x.0.as_str()),
                            current_token.typ
                        );
                    }
                }
                "arglist" | "test" => {
                    let is_arr_end = current_token.typ.starts_with("literal-a")
                        && current_token.typ.ends_with("-end");
                    if is_arr_end {
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            codegen_array_literal.clone(),
                        ));
                        codegen_array_literal = String::new();
                    } else if current_token.typ.starts_with("literal-") {
                        if current_state == "test" && test_parameter_found {
                            bail!(
                                "Multiple literals (in this case, the {} \"{}\") provided as parameters for a test-style construct.",
                                current_token.typ,
                                current_token.content
                            );
                        }
                        if current_state == "test" {
                            test_parameter_found = true;
                        }
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            current_token.content.clone(),
                        ));
                    } else if current_token.typ == "command"
                        || current_token.typ.starts_with("ident-r-")
                    {
                        let cond1 = current_token.content == "return"
                            || current_token.content == "new"
                            || current_token.content == "set";
                        let cond2 =
                            current_state == "test" && test_parameter_found;
                        if cond1 || cond2 {
                            codegen_command_invocation_arglist(
                                target_lang,
                                &mut codegen_routine_type,
                                &mut codegen_routine_name,
                                &mut codegen_arg_list,
                                &mut codegen_last_known_arglist_count,
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                            )?;
                            codegen_command_invocation_end(
                                target_lang,
                                &mut codegen_routine_type,
                                &mut codegen_routine_name,
                                &mut codegen_arg_list,
                                &mut block_stack,
                                &state_stack,
                                &mut codegen_invocation_level,
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                            )?;
                            if current_state == "test" {
                                test_parameter_found = false;
                            }
                            state_stack.pop();
                            j = j.saturating_sub(1);
                            if codegen_test_indent_deferred {
                                codegen_indent_action(
                                    target_lang,
                                    codegen_indent,
                                    &mut output,
                                    &mut codegen_new_line,
                                    &mut codegen_newline_looking_for_spaces,
                                )?;
                                codegen_test_indent_deferred = false;
                                state_stack.push("code".to_string());
                                block_stack.push((
                                    "plain-block".to_string(),
                                    String::new(),
                                ));
                            }
                        } else {
                            if current_state != "test" {
                                codegen_command_invocation_arglist(
                                    target_lang,
                                    &mut codegen_routine_type,
                                    &mut codegen_routine_name,
                                    &mut codegen_arg_list,
                                    &mut codegen_last_known_arglist_count,
                                    &mut output,
                                    &mut codegen_new_line,
                                    &mut codegen_newline_looking_for_spaces,
                                )?;
                                if !tokens.get(j.saturating_sub(1)).is_some_and(
                                    |t| codegen_is_test_command(&t.content),
                                ) {
                                    if codegen_last_known_arglist_count != 0 {
                                        codegen_command_invocation_arg_separator(target_lang, &mut output, &mut codegen_new_line, &mut codegen_newline_looking_for_spaces)?;
                                    }
                                }
                            }
                            codegen_routine_name =
                                current_token.content.clone();
                            if current_token.typ.starts_with("ident-r-") {
                                codegen_routine_name = ascii_dec_list_to_text(
                                    &current_token.content,
                                );
                            }
                            codegen_command_invocation_start(
                                target_lang,
                                &mut codegen_routine_name,
                                &mut codegen_routine_type,
                                &mut codegen_arg_list,
                                &block_stack,
                                &state_stack,
                                typecheck_build,
                                codegen_indent,
                                &mut codegen_invocation_level,
                                &mut token_lookahead,
                                debug_build,
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                            )?;
                            if current_state == "test" {
                                test_parameter_found = true;
                            }
                            state_stack.push("arglist".to_string());
                            block_stack.push((
                                "arglist-command".to_string(),
                                current_token.content.clone(),
                            ));
                        }
                    } else if current_token.typ.starts_with("ident-") {
                        if current_state == "test" && test_parameter_found {
                            bail!(
                                "Multiple identifiers (in this case, the {} \"{}\") provided as parameters for a test-style construct.",
                                current_token.typ,
                                current_token.content
                            );
                        }
                        if current_state == "test" {
                            test_parameter_found = true;
                        }
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            ascii_dec_list_to_text(&current_token.content),
                        ));
                    } else if current_token.typ == "indent" {
                        if test_parameter_found {
                            if current_state == "test" {
                                test_parameter_found = false;
                            }
                            codegen_command_invocation_arglist(
                                target_lang,
                                &mut codegen_routine_type,
                                &mut codegen_routine_name,
                                &mut codegen_arg_list,
                                &mut codegen_last_known_arglist_count,
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                            )?;
                            codegen_command_invocation_end(
                                target_lang,
                                &mut codegen_routine_type,
                                &mut codegen_routine_name,
                                &mut codegen_arg_list,
                                &mut block_stack,
                                &state_stack,
                                &mut codegen_invocation_level,
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                            )?;
                            state_stack.pop();
                            if codegen_test_indent_deferred {
                                codegen_indent_action(
                                    target_lang,
                                    codegen_indent,
                                    &mut output,
                                    &mut codegen_new_line,
                                    &mut codegen_newline_looking_for_spaces,
                                )?;
                                codegen_test_indent_deferred = false;
                                state_stack.push("code".to_string());
                                block_stack.push((
                                    "plain-block".to_string(),
                                    String::new(),
                                ));
                            }
                            j = j.saturating_sub(1);
                        }
                    } else if current_token.typ == "newline" {
                        if current_state != "test" {
                            if block_stack.last().is_none_or(|b| b.0 != "else")
                            {
                                codegen_command_invocation_arglist(
                                    target_lang,
                                    &mut codegen_routine_type,
                                    &mut codegen_routine_name,
                                    &mut codegen_arg_list,
                                    &mut codegen_last_known_arglist_count,
                                    &mut output,
                                    &mut codegen_new_line,
                                    &mut codegen_newline_looking_for_spaces,
                                )?;
                            }
                            codegen_command_invocation_end(
                                target_lang,
                                &mut codegen_routine_type,
                                &mut codegen_routine_name,
                                &mut codegen_arg_list,
                                &mut block_stack,
                                &state_stack,
                                &mut codegen_invocation_level,
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                            )?;
                            state_stack.pop();
                            j = j.saturating_sub(1);
                        }
                        if current_state == "test" && !test_parameter_found {
                            codegen_output(
                                &mut output,
                                &mut codegen_new_line,
                                &mut codegen_newline_looking_for_spaces,
                                "\n",
                            );
                            codegen_test_indent_deferred = true;
                        }
                    } else if current_token.typ == "inline-arglist-end" {
                        codegen_command_invocation_arglist(
                            target_lang,
                            &mut codegen_routine_type,
                            &mut codegen_routine_name,
                            &mut codegen_arg_list,
                            &mut codegen_last_known_arglist_count,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        codegen_command_invocation_end(
                            target_lang,
                            &mut codegen_routine_type,
                            &mut codegen_routine_name,
                            &mut codegen_arg_list,
                            &mut block_stack,
                            &state_stack,
                            &mut codegen_invocation_level,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        codegen_command_invocation_arg_separator(
                            target_lang,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        state_stack.pop();
                    } else {
                        codegen_command_invocation_arglist(
                            target_lang,
                            &mut codegen_routine_type,
                            &mut codegen_routine_name,
                            &mut codegen_arg_list,
                            &mut codegen_last_known_arglist_count,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        codegen_command_invocation_end(
                            target_lang,
                            &mut codegen_routine_type,
                            &mut codegen_routine_name,
                            &mut codegen_arg_list,
                            &mut block_stack,
                            &state_stack,
                            &mut codegen_invocation_level,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        state_stack.pop();
                        j = j.saturating_sub(1);
                        if current_state == "test" {
                            test_parameter_found = false;
                        }
                        state_stack.push("code".to_string());
                    }
                }
                "routine-definition" => {
                    if current_token.typ.starts_with("ident-") {
                        codegen_arg_list.push((
                            current_token.typ.clone(),
                            ascii_dec_list_to_text(&current_token.content),
                        ));
                    } else if current_token.typ == "indent"
                        || current_token.typ == "newline"
                    {
                        codegen_routine_definition_start(
                            target_lang,
                            &mut codegen_routine_name,
                            &mut codegen_routine_type,
                            &mut codegen_arg_list,
                            &filename,
                            debug_build,
                            typecheck_build,
                            &mut codegen_indent,
                            &mut output,
                            &mut codegen_new_line,
                            &mut codegen_newline_looking_for_spaces,
                        )?;
                        if let Some(last_state) = state_stack.last_mut() {
                            *last_state = "routine-definition-end".to_string();
                        }
                        state_stack.push("code".to_string());
                        if current_token.typ == "newline"
                            && tokens
                                .get(j.saturating_add(1))
                                .is_some_and(|t| t.typ == "indent")
                        {
                            j = j.saturating_add(1);
                        }
                    } else {
                        bail!(
                            "Routine definition unexpected token type {}",
                            current_token.typ
                        );
                    }
                }
                "routine-definition-end" => {
                    state_stack.pop();
                    j = j.saturating_sub(1);
                }
                "root" => {}
                _ => {
                    bail!("Unimplemented code generation state {current_state}")
                }
            }
        }

        j = j.saturating_add(1);
    }

    if block_stack.len() != 1
        || block_stack
            .first()
            .is_none_or(|b| b.0 != "root" || !b.1.is_empty())
    {
        bail!(
            "Internal error: not all blocks were consumed! block stack: {block_stack:?}"
        );
    }

    Ok(output.into_bytes())
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use crate::get_stagel_data;

    use super::*;

    #[crate::ctb_test]
    fn test_parse_and_codegen() {
        // Load fixture files from data/fixtures
        let html_content =
            get_stagel_data("fixtures/format-html.stagel").unwrap();

        let parsed_html =
            crate::parse::parse(&html_content, "format-html").unwrap();

        // Output parsed result
        assert!(!parsed_html.is_empty());

        let js_code = codegen(&parsed_html, "js", true, true).unwrap();
        let js_str = String::from_utf8(js_code).unwrap();
        assert!(js_str.contains("async function dcaToHtml("));

        let bash_code = codegen(&parsed_html, "bash", true, true).unwrap();
        let bash_str = String::from_utf8(bash_code).unwrap();
        assert!(bash_str.contains("dcaToHtml() {"));
    }

    #[crate::ctb_test]
    fn test_parse_and_codegen_ascii() {
        let ascii_content =
            get_stagel_data("fixtures/format-ascii.stagel").unwrap();

        let parsed_ascii =
            crate::parse::parse(&ascii_content, "format-ascii").unwrap();
        assert!(!parsed_ascii.is_empty());

        let js_code = codegen(&parsed_ascii, "js", true, true).unwrap();
        let js_str = String::from_utf8(js_code).unwrap();
        assert!(js_str.contains("async function dcaFromAscii("));
        assert!(js_str.contains("async function dcaToAscii("));

        let bash_code = codegen(&parsed_ascii, "bash", true, true).unwrap();
        let bash_str = String::from_utf8(bash_code).unwrap();
        assert!(bash_str.contains("dcaFromAscii() {"));
        assert!(bash_str.contains("dcaToAscii() {"));
    }

    fn compare_fixture(base_name: &str) {
        let input_path = format!("fixtures/{base_name}.stagel");
        let input_content = get_stagel_data(&input_path)
            .unwrap_or_else(|| panic!("Failed to load {input_path}"));

        // 1. Compare parsing result
        let parsed = crate::parse::parse(&input_content, base_name).unwrap();
        let expected_parsed_path =
            format!("fixtures/{base_name}.stagel.parsed");
        let expected_parsed = get_stagel_data(&expected_parsed_path)
            .unwrap_or_else(|| panic!("Failed to load {expected_parsed_path}"));

        if parsed != expected_parsed {
            let parsed_str = String::from_utf8_lossy(&parsed);
            let expected_str = String::from_utf8_lossy(&expected_parsed);
            assert_eq!(
                parsed_str, expected_str,
                "Parsed mismatch for {base_name}"
            );
        }

        // 2. Compare codegen results for all combinations
        for target_lang in &["js", "bash"] {
            for debug in &[true, false] {
                for typechecks in &[true, false] {
                    let generated =
                        codegen(&parsed, target_lang, *debug, *typechecks)
                            .unwrap();

                    let debug_str = if *debug { "debug" } else { "nodebug" };
                    let typechecks_str = if *typechecks {
                        "typechecks"
                    } else {
                        "notypechecks"
                    };
                    let expected_codegen_path = format!(
                        "fixtures/{base_name}.stagel.out-{target_lang}-{debug_str}-{typechecks_str}"
                    );

                    let expected_codegen =
                        get_stagel_data(&expected_codegen_path).unwrap_or_else(
                            || panic!("Failed to load {expected_codegen_path}"),
                        );

                    if generated != expected_codegen {
                        let generated_str = String::from_utf8_lossy(&generated);
                        let expected_str =
                            String::from_utf8_lossy(&expected_codegen);
                        assert_eq!(
                            generated_str, expected_str,
                            "Codegen mismatch for {base_name} (lang: {target_lang}, debug: {debug}, typechecks: {typechecks})"
                        );
                    }
                }
            }
        }
    }

    #[crate::ctb_test]
    fn test_all_fixtures_byte_by_byte() {
        compare_fixture("format-html");
        compare_fixture("format-ascii");
        compare_fixture("format-utf8");
        compare_fixture("format-utf8-tests");
    }
}
