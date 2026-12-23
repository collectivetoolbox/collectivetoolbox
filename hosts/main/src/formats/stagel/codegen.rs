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

//! StageL code generation and bytecode emission utilities.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::Token;

mod driver;
pub use driver::codegen;

fn ascii_dec_list_to_text(s: &str) -> String {
    s.split_whitespace()
        .filter_map(|x| x.parse::<u8>().ok())
        .map(char::from)
        .collect()
}

fn codegen_output(
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
    s: &str,
) {
    output.push_str(s);
    if s.ends_with('\n')
        || (*codegen_newline_looking_for_spaces && s.ends_with("    "))
    {
        *codegen_new_line = true;
        *codegen_newline_looking_for_spaces = true;
    } else {
        *codegen_new_line = false;
    }
}

fn codegen_print_indentation_spaces(
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
    codegen_indent: usize,
    force: bool,
) {
    for _ in 0..codegen_indent {
        if force || *codegen_new_line {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "    ",
            );
        }
    }
}

fn codegen_format_type(
    _target_lang: &str,
    t: &str,
    uppercase_first: bool,
    dont_die: bool,
) -> Result<String> {
    let result = match t {
        "literal-b" | "ident-b" | "ident-r-b" => "bool",
        "literal-n" | "ident-n" | "ident-r-n" => "int",
        "literal-s" | "ident-s" | "ident-r-s" => "str",
        "ident-g" => "generic",
        "ident-ab" | "ident-r-ab" => "boolArray",
        "ident-an" | "ident-r-an" => "intArray",
        "ident-as" | "ident-r-as" => "strArray",
        "ident-ga" => "genericArray",
        "ident-gi" => "genericItem",
        "ident-r-v" => "void",
        _ => "",
    };
    if result.is_empty() {
        if dont_die {
            return Ok(String::new());
        }
        bail!("{t} is not a recognized type!");
    }
    if uppercase_first {
        let mut chars = result.chars();
        match chars.next() {
            None => Ok(String::new()),
            Some(f) => {
                Ok(f.to_uppercase().collect::<String>() + chars.as_str())
            }
        }
    } else {
        Ok(result.to_string())
    }
}

fn codegen_string_literal_delim(
    target_lang: &str,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if target_lang == "js" || target_lang == "bash" || target_lang == "sh" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            "'",
        );
    } else {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            "\"",
        );
    }
    Ok(())
}

fn codegen_literal(
    target_lang: &str,
    typ: &str,
    val: &str,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if typ == "literal-s" {
        let temp = ascii_dec_list_to_text(val);
        codegen_string_literal_delim(
            target_lang,
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
        )?;
        if target_lang == "bash" || target_lang == "sh" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &temp,
            );
        } else {
            let escaped = temp.replace('\\', "\\\\");
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &escaped,
            );
        }
        codegen_string_literal_delim(
            target_lang,
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
        )?;
    } else if typ == "literal-n" || typ == "literal-b" {
        if target_lang == "bash" || target_lang == "sh" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &format!("'{val}'"),
            );
        } else {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                val,
            );
        }
    } else if typ.starts_with("literal-a") {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            val,
        );
    }
    Ok(())
}

fn codegen_reference(
    target_lang: &str,
    is_assignment_target: bool,
    typ: &str,
    name: &str,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    let uppercase_name = {
        let mut chars = name.chars();
        match chars.next() {
            None => String::new(),
            Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        }
    };
    if target_lang == "js" {
        let formatted_type =
            codegen_format_type(target_lang, typ, false, false)?;
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &formatted_type,
        );
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &uppercase_name,
        );
    } else if target_lang == "bash" || target_lang == "sh" {
        let is_array = typ.starts_with("ident-a")
            || typ == "ident-ga"
            || typ == "ident-gi";
        if is_array {
            if is_assignment_target {
                let formatted_type =
                    codegen_format_type(target_lang, typ, false, false)?;
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &formatted_type,
                );
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &uppercase_name,
                );
            } else {
                let formatted_type =
                    codegen_format_type(target_lang, typ, false, false)?;
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!(
                        "\"$(join_by $'\\037' \"${{{formatted_type}{uppercase_name}[@]}}\")\""
                    ),
                );
            }
        } else {
            if !is_assignment_target {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "\"$",
                );
            }
            let formatted_type =
                codegen_format_type(target_lang, typ, false, false)?;
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &formatted_type,
            );
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &uppercase_name,
            );
            if !is_assignment_target {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "\"",
                );
            }
        }
    }
    Ok(())
}

fn codegen_initialize_type(
    target_lang: &str,
    t: &str,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if target_lang == "bash" || target_lang == "sh" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            "=",
        );
    } else {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            " = ",
        );
    }
    match t {
        "bool" => {
            codegen_literal(
                target_lang,
                "literal-b",
                "false",
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
        }
        "int" => {
            codegen_literal(
                target_lang,
                "literal-n",
                "0",
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
        }
        "str" => {
            codegen_string_literal_delim(
                target_lang,
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
            codegen_string_literal_delim(
                target_lang,
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
        }
        "boolArray" | "intArray" | "strArray" | "genericArray" => {
            if target_lang == "bash" || target_lang == "sh" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "()",
                );
            } else {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "[]",
                );
            }
        }
        _ => bail!("Initialize requested for unexpected type of {t}."),
    }
    Ok(())
}

fn codegen_start_array(
    target_lang: &str,
    state_stack: &[String],
    block_stack: &[(String, String)],
    _element_type: &str,
) -> String {
    if target_lang == "js" {
        "[ ".to_string()
    } else if target_lang == "bash" || target_lang == "sh" {
        let in_arglist = state_stack.last().is_some_and(|s| s == "arglist");
        let is_not_set = block_stack.last().is_none_or(|b| b.1 != "set");
        if in_arglist && is_not_set {
            "\"$(join_by $'\\037' ".to_string()
        } else {
            "( ".to_string()
        }
    } else {
        "[ ".to_string()
    }
}

fn codegen_end_array(
    target_lang: &str,
    state_stack: &[String],
    block_stack: &[(String, String)],
) -> String {
    if target_lang == "js" {
        " ]".to_string()
    } else if target_lang == "bash" || target_lang == "sh" {
        let in_arglist = state_stack
            .get(state_stack.len().saturating_sub(2))
            .map(String::as_str)
            == Some("arglist");
        let is_not_set = block_stack.last().is_none_or(|b| b.1 != "set");
        if in_arglist && is_not_set {
            ")\"".to_string()
        } else {
            " )".to_string()
        }
    } else {
        " ]".to_string()
    }
}

fn codegen_array_entry_delimiter(
    target_lang: &str,
    end_of_line: bool,
) -> String {
    if target_lang == "js" {
        if end_of_line {
            ",".to_string()
        } else {
            ", ".to_string()
        }
    } else {
        " ".to_string()
    }
}

fn codegen_format_argument(
    target_lang: &str,
    arg_type: &str,
    arg_name: &str,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    let formatted_type =
        codegen_format_type(target_lang, arg_type, false, false)?;
    let uppercase_name = {
        let mut chars = arg_name.chars();
        match chars.next() {
            None => String::new(),
            Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        }
    };
    if target_lang == "js" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &formatted_type,
        );
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &uppercase_name,
        );
    } else if target_lang == "bash" {
        if formatted_type == "boolArray"
            || formatted_type == "intArray"
            || formatted_type == "strArray"
            || formatted_type == "genericArray"
            || formatted_type == "genericItem"
        {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &format!(
                    "\"$(join_by $'\\037' \"${{{formatted_type}{uppercase_name}[@]}}\")\""
                ),
            );
        } else {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &format!("\"${formatted_type}{uppercase_name}\""),
            );
        }
    }
    Ok(())
}

fn codegen_comment(
    target_lang: &str,
    comment_text: &str,
    codegen_indent: usize,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    codegen_print_indentation_spaces(
        output,
        codegen_new_line,
        codegen_newline_looking_for_spaces,
        codegen_indent,
        false,
    );
    if target_lang == "js" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &format!("/*{comment_text} */\n"),
        );
    } else if target_lang == "bash" || target_lang == "sh" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &format!("#{comment_text}\n"),
        );
    }
    Ok(())
}

fn codegen_indent_action(
    target_lang: &str,
    codegen_indent: usize,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if *codegen_new_line {
        codegen_print_indentation_spaces(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            codegen_indent,
            false,
        );
    }
    if target_lang == "js" {
        if !*codegen_new_line {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                " ",
            );
        }
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            "{\n",
        );
    } else if target_lang == "bash" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            "\n",
        );
    }
    Ok(())
}

fn codegen_dedent_action(
    target_lang: &str,
    codegen_indent: usize,
    block_stack: &[(String, String)],
    next_token_content: &str,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    codegen_print_indentation_spaces(
        output,
        codegen_new_line,
        codegen_newline_looking_for_spaces,
        codegen_indent,
        false,
    );
    if target_lang == "js" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            "}\n",
        );
    } else if target_lang == "bash" {
        let len = block_stack.len();
        // Reason for fallback: empty block stack defaults grandparent block type string to empty
        let grandparent_type = block_stack
            .get(len.saturating_sub(2))
            .map_or("", |x| x.0.as_str());
        if grandparent_type == "test-body-if"
            || grandparent_type == "test-body-elif"
            || grandparent_type == "test-body-else"
        {
            if next_token_content != "else" && next_token_content != "elif" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "fi\n",
                );
            }
        } else if grandparent_type == "test-body-while" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "done\n",
            );
        } else {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "}\n",
            );
        }
    }
    Ok(())
}

fn block_stack_remove_last(
    block_stack: &mut Vec<(String, String)>,
) -> Result<()> {
    let len = block_stack.len();
    if len >= 2
        && block_stack
            .get(len.saturating_sub(1))
            .is_some_and(|b| b.1.is_empty() && b.0 == "plain-block")
        && block_stack
            .get(len.saturating_sub(2))
            .is_some_and(|b| b.0 == "test")
    {
        block_stack.pop();
    }
    if let Some(target) = block_stack.last() {
        if target.0 == "root" {
            bail!("Internal error: Trying to remove root block!");
        }
    } else {
        bail!("Internal error: block stack is empty!");
    }
    block_stack.pop();
    Ok(())
}

fn codegen_get_current_routine_type(
    target_lang: &str,
    block_stack: &[(String, String)],
) -> Result<String> {
    let mut counter = block_stack.len();
    while counter > 0 {
        counter = counter.saturating_sub(1);
        let t = &block_stack
            .get(counter)
            .context("Invalid block stack index")?
            .0;
        if codegen_format_type(target_lang, t, false, true).is_ok() {
            let formatted = codegen_format_type(target_lang, t, false, true)?;
            if !formatted.is_empty() {
                return Ok(t.clone());
            }
        }
    }
    Ok(String::new())
}

fn codegen_routine_definition_pre_end(
    target_lang: &str,
    codegen_routine_type: &str,
    debug_build: bool,
    codegen_indent: usize,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if target_lang == "js" || target_lang == "bash" {
        if codegen_routine_type == "ident-r-v" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "\n",
            );
            codegen_print_indentation_spaces(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_indent.saturating_add(1),
                false,
            );
        }
        if debug_build {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "StageL_internalDebugStackExit",
            );
            if target_lang == "bash" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    ";",
                );
            } else {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "();",
                );
            }
        }
        if codegen_routine_type == "ident-r-v" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "\n",
            );
        } else {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                " ",
            );
        }
    }
    Ok(())
}

fn codegen_routine_definition_start(
    target_lang: &str,
    codegen_routine_name: &mut String,
    codegen_routine_type: &mut String,
    codegen_arg_list: &mut Vec<(String, String)>,
    filename: &str,
    debug_build: bool,
    typecheck_build: bool,
    codegen_indent: &mut usize,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if target_lang == "js" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &format!("async function {codegen_routine_name}("),
        );
        let argument_count = codegen_arg_list.len();
        for (k, (arg_type, arg_name)) in codegen_arg_list.iter().enumerate() {
            let formatted_type =
                codegen_format_type(target_lang, arg_type, false, false)?;
            let uppercase_name = {
                let mut chars = arg_name.chars();
                match chars.next() {
                    None => String::new(),
                    Some(f) => {
                        f.to_uppercase().collect::<String>() + chars.as_str()
                    }
                }
            };
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &formatted_type,
            );
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &uppercase_name,
            );
            if k != argument_count.saturating_sub(1) {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    ", ",
                );
            }
        }
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            ") {\n",
        );
    } else if target_lang == "bash" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            &format!("{codegen_routine_name}() {{\n"),
        );
    }

    *codegen_indent = (*codegen_indent).saturating_add(1);
    codegen_print_indentation_spaces(
        output,
        codegen_new_line,
        codegen_newline_looking_for_spaces,
        *codegen_indent,
        false,
    );
    *codegen_indent = (*codegen_indent).saturating_sub(1);

    let argument_count = codegen_arg_list.len();
    if target_lang == "bash" {
        for (k, (arg_type, arg_name)) in codegen_arg_list.iter().enumerate() {
            let formatted_type =
                codegen_format_type(target_lang, arg_type, false, false)?;
            let uppercase_name = {
                let mut chars = arg_name.chars();
                match chars.next() {
                    None => String::new(),
                    Some(f) => {
                        f.to_uppercase().collect::<String>() + chars.as_str()
                    }
                }
            };
            let is_array = formatted_type == "boolArray"
                || formatted_type == "intArray"
                || formatted_type == "strArray"
                || formatted_type == "genericArray"
                || formatted_type == "genericItem";

            let is_last = k == argument_count.saturating_sub(1);
            if is_array {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!(
                        "IFS=$'\\037' read -r -a {formatted_type}{uppercase_name} <<< \"$1\"; shift"
                    ),
                );
            } else if is_last && !debug_build {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("{formatted_type}{uppercase_name}=\"$1\""),
                );
            } else {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("{formatted_type}{uppercase_name}=\"$1\"; shift"),
                );
            }
            if !is_last || debug_build {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "; ",
                );
            }
        }
    }

    if debug_build {
        for (arg_type, arg_name) in codegen_arg_list.iter() {
            let formatted_type =
                codegen_format_type(target_lang, arg_type, false, false)?;
            let uppercase_name = {
                let mut chars = arg_name.chars();
                match chars.next() {
                    None => String::new(),
                    Some(f) => {
                        f.to_uppercase().collect::<String>() + chars.as_str()
                    }
                }
            };
            if target_lang == "js" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!(
                        "StageL_internalDebugCollect('{formatted_type} {uppercase_name} = ' + {formatted_type}{uppercase_name} + '; '); "
                    ),
                );
            } else if target_lang == "bash" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!(
                        "StageL_internalDebugCollect \"{formatted_type} {uppercase_name} = ${formatted_type}{uppercase_name}; \"; "
                    ),
                );
            }
        }
        if target_lang == "js" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &format!(
                    "StageL_internalDebugStackEnter('{codegen_routine_name}:{filename}');"
                ),
            );
        } else if target_lang == "bash" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &format!(
                    "StageL_internalDebugStackEnter '{codegen_routine_name}:{filename}';"
                ),
            );
        }
    }

    if argument_count != 0 || codegen_routine_type != "ident-r-v" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            " ",
        );
    }

    if typecheck_build {
        for (k, (arg_type, arg_name)) in codegen_arg_list.iter().enumerate() {
            if k != 0 {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    " ",
                );
            }
            let formatted_type =
                codegen_format_type(target_lang, arg_type, true, false)?;
            if target_lang == "js" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("StageL_assertIs{formatted_type}("),
                );
                codegen_format_argument(
                    target_lang,
                    arg_type,
                    arg_name,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    ");",
                );
            } else if target_lang == "bash" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("StageL_assertIs{formatted_type} "),
                );
                codegen_format_argument(
                    target_lang,
                    arg_type,
                    arg_name,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
                if k != argument_count.saturating_sub(1) {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        ";",
                    );
                }
            }
        }
    }

    if argument_count != 0 && codegen_routine_type != "ident-r-v" {
        if target_lang != "bash" {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                " ",
            );
        }
    }

    if codegen_routine_type != "ident-r-v" {
        if target_lang == "js" {
            let formatted_ret_type = codegen_format_type(
                target_lang,
                codegen_routine_type,
                false,
                false,
            )?;
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                &format!("let {formatted_ret_type}Return;"),
            );
        }
    }

    codegen_output(
        output,
        codegen_new_line,
        codegen_newline_looking_for_spaces,
        "\n\n",
    );
    codegen_routine_type.clear();
    codegen_routine_name.clear();
    codegen_arg_list.clear();
    Ok(())
}

fn codegen_is_test_command(s: &str) -> bool {
    s == "if" || s == "elif" || s == "while"
}

fn codegen_command_invocation_arglist(
    target_lang: &str,
    codegen_routine_type: &mut String,
    codegen_routine_name: &mut String,
    codegen_arg_list: &mut Vec<(String, String)>,
    codegen_last_known_arglist_count: &mut usize,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    let argument_count = codegen_arg_list.len();
    for (k, (arg_type, arg_val)) in codegen_arg_list.iter().enumerate() {
        if arg_type.starts_with("literal-") {
            codegen_literal(
                target_lang,
                arg_type,
                arg_val,
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
        } else {
            codegen_reference(
                target_lang,
                false,
                arg_type,
                arg_val,
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
        }
        if k != argument_count.saturating_sub(1) {
            codegen_command_invocation_arg_separator(
                target_lang,
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
        }
    }
    *codegen_last_known_arglist_count = argument_count;
    codegen_routine_type.clear();
    codegen_routine_name.clear();
    codegen_arg_list.clear();
    Ok(())
}

fn codegen_command_invocation_arg_separator(
    target_lang: &str,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if target_lang == "js" {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            ", ",
        );
    } else {
        codegen_output(
            output,
            codegen_new_line,
            codegen_newline_looking_for_spaces,
            " ",
        );
    }
    Ok(())
}

fn codegen_command_invocation_end(
    target_lang: &str,
    codegen_routine_type: &mut String,
    codegen_routine_name: &mut String,
    codegen_arg_list: &mut Vec<(String, String)>,
    block_stack: &mut Vec<(String, String)>,
    state_stack: &[String],
    codegen_invocation_level: &mut usize,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    if codegen_routine_name == "return" || codegen_routine_name == "new" {
        bail!(
            "Internal error (this is a bug): codegenCommandInvocationEnd called for return/new"
        );
    }
    if target_lang == "js" {
        let mut skip_paren = false;
        if let Some(last) = block_stack.last() {
            if last.0 == "command"
                && (last.1 == "new"
                    || last.1 == "return"
                    || last.1 == "set"
                    || last.1 == "else"
                    || last.1 == "debugger")
            {
                skip_paren = true;
            }
        }
        if !skip_paren {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                ")",
            );
        }
    } else if target_lang == "bash" {
        // Reason for fallback: empty block stack defaults last block type string to empty
        let last_block = block_stack.last().map_or("", |b| b.1.as_str());
        if last_block == "if" || last_block == "elif" || last_block == "while" {
            if last_block == "while" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    " ]]; do",
                );
            } else {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    " ]]; then",
                );
            }
        } else if *codegen_invocation_level != 0 {
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                ")\"",
            );
            *codegen_invocation_level =
                (*codegen_invocation_level).saturating_sub(1);
        }
    }

    if !state_stack.contains(&"test".to_string()) {
        let is_not_arglist = state_stack
            .get(state_stack.len().saturating_sub(2))
            .is_none_or(|s| s != "arglist");
        let last_block_is_not_else =
            block_stack.last().is_none_or(|b| b.0 != "else");
        if is_not_arglist && last_block_is_not_else {
            if target_lang == "js" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    ";",
                );
            }
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "\n",
            );
        }
    }
    block_stack_remove_last(block_stack)?;
    codegen_routine_type.clear();
    codegen_routine_name.clear();
    codegen_arg_list.clear();
    Ok(())
}

fn codegen_command_invocation_start(
    target_lang: &str,
    codegen_routine_name: &mut String,
    codegen_routine_type: &mut String,
    codegen_arg_list: &mut Vec<(String, String)>,
    block_stack: &[(String, String)],
    _state_stack: &[String],
    typecheck_build: bool,
    codegen_indent: usize,
    codegen_invocation_level: &mut usize,
    token_lookahead: &mut String,
    debug_build: bool,
    output: &mut String,
    codegen_new_line: &mut bool,
    codegen_newline_looking_for_spaces: &mut bool,
) -> Result<()> {
    match codegen_routine_name.as_str() {
        "new" => {
            if codegen_arg_list
                .iter()
                .any(|arg| arg.0.starts_with("ident-r-"))
            {
                bail!(
                    "Sorry, invoking functions isn't available when declaring a variable. Please use set to assign it after declaration."
                );
            }
            codegen_print_indentation_spaces(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_indent,
                false,
            );
            if target_lang == "js" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "let ",
                );
            }
            let len = codegen_arg_list.len();
            if len >= 2 {
                let arg_minus_2 = codegen_arg_list
                    .get(len.saturating_sub(2))
                    .context("Missing arg minus 2")?;
                let arg_minus_1 = codegen_arg_list
                    .get(len.saturating_sub(1))
                    .context("Missing arg minus 1")?;
                codegen_reference(
                    target_lang,
                    true,
                    &arg_minus_2.0,
                    &arg_minus_2.1,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
                if target_lang == "bash" {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        "=",
                    );
                } else {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        " = ",
                    );
                }
                codegen_literal(
                    target_lang,
                    &arg_minus_1.0,
                    &arg_minus_1.1,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
            } else {
                let arg_minus_1 = codegen_arg_list
                    .get(len.saturating_sub(1))
                    .context("Missing arg minus 1")?;
                codegen_reference(
                    target_lang,
                    true,
                    &arg_minus_1.0,
                    &arg_minus_1.1,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
                if token_lookahead.starts_with("ident-")
                    || token_lookahead.starts_with("literal-")
                {
                    if target_lang == "bash" {
                        codegen_output(
                            output,
                            codegen_new_line,
                            codegen_newline_looking_for_spaces,
                            "=",
                        );
                    } else {
                        codegen_output(
                            output,
                            codegen_new_line,
                            codegen_newline_looking_for_spaces,
                            " = ",
                        );
                    }
                    *token_lookahead = String::new();
                } else {
                    let formatted = codegen_format_type(
                        target_lang,
                        &arg_minus_1.0,
                        false,
                        false,
                    )?;
                    if formatted != "generic" && formatted != "genericItem" {
                        codegen_initialize_type(
                            target_lang,
                            &formatted,
                            output,
                            codegen_new_line,
                            codegen_newline_looking_for_spaces,
                        )?;
                    }
                }
            }
        }
        "return" => {
            if codegen_arg_list
                .iter()
                .any(|arg| arg.0.starts_with("ident-r-"))
            {
                bail!(
                    "Sorry, invoking functions isn't available when returning. Please assign the value to a variable and return that."
                );
            }
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                "\n",
            );
            codegen_print_indentation_spaces(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_indent,
                false,
            );
            let return_type =
                codegen_get_current_routine_type(target_lang, block_stack)?;
            if return_type.is_empty() {
                bail!("Tried to return, but was not inside a routine!");
            }
            let formatted_ret_type =
                codegen_format_type(target_lang, &return_type, false, false)?;
            if target_lang == "js" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("{formatted_ret_type}Return = "),
                );
            } else if target_lang == "bash" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("{formatted_ret_type}Return="),
                );
            }
            let last_arg =
                codegen_arg_list.last().context("Missing last arg")?;
            let last_arg_type = &last_arg.0;
            let last_arg_val = &last_arg.1;
            if last_arg_type.starts_with("ident-") {
                codegen_reference(
                    target_lang,
                    false,
                    last_arg_type,
                    last_arg_val,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
            } else {
                codegen_literal(
                    target_lang,
                    last_arg_type,
                    last_arg_val,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
            }
            if typecheck_build {
                let formatted_upper = codegen_format_type(
                    target_lang,
                    &return_type,
                    true,
                    false,
                )?;
                let formatted_lower = codegen_format_type(
                    target_lang,
                    &return_type,
                    false,
                    false,
                )?;
                if target_lang == "js" {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        &format!(
                            "; StageL_assertIs{formatted_upper}({formatted_lower}Return); "
                        ),
                    );
                } else if target_lang == "bash" {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        &format!("; StageL_assertIs{formatted_upper} "),
                    );
                    codegen_format_argument(
                        target_lang,
                        &return_type,
                        "return",
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                    )?;
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        "; ",
                    );
                }
            } else {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    ";",
                );
            }
            codegen_routine_definition_pre_end(
                target_lang,
                &return_type,
                debug_build,
                codegen_indent,
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
            )?;
            let formatted_lower =
                codegen_format_type(target_lang, &return_type, false, false)?;
            if target_lang == "js" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("return {formatted_lower}Return;\n"),
                );
            } else if target_lang == "bash" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "print ",
                );
                codegen_format_argument(
                    target_lang,
                    &return_type,
                    "return",
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    "\n",
                );
            }
        }
        "if" | "elif" | "while" => {
            codegen_print_indentation_spaces(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_indent,
                false,
            );
            if target_lang == "js" {
                if codegen_routine_name == "elif" {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        "else if (",
                    );
                } else {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        &format!("{codegen_routine_name} ("),
                    );
                }
            } else if target_lang == "bash" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("{codegen_routine_name} [[ \"true\" == "),
                );
            }
        }
        "else" | "debugger" => {
            codegen_print_indentation_spaces(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_indent,
                false,
            );
            codegen_output(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_routine_name,
            );
        }
        "set" => {
            codegen_print_indentation_spaces(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_indent,
                false,
            );
            let len = codegen_arg_list.len();
            if len >= 2 {
                let arg_minus_2 = codegen_arg_list
                    .get(len.saturating_sub(2))
                    .context("Missing arg minus 2")?;
                let arg_minus_1 = codegen_arg_list
                    .get(len.saturating_sub(1))
                    .context("Missing arg minus 1")?;
                codegen_reference(
                    target_lang,
                    true,
                    &arg_minus_2.0,
                    &arg_minus_2.1,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
                if target_lang == "js" {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        " = ",
                    );
                    codegen_literal(
                        target_lang,
                        &arg_minus_1.0,
                        &arg_minus_1.1,
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                    )?;
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        ";\n",
                    );
                } else if target_lang == "bash" {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        "=",
                    );
                    codegen_literal(
                        target_lang,
                        &arg_minus_1.0,
                        &arg_minus_1.1,
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                    )?;
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        "\n",
                    );
                }
            } else {
                let arg_minus_1 = codegen_arg_list
                    .get(len.saturating_sub(1))
                    .context("Missing arg minus 1")?;
                codegen_reference(
                    target_lang,
                    true,
                    &arg_minus_1.0,
                    &arg_minus_1.1,
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                )?;
                if target_lang == "bash" {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        "=",
                    );
                } else {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        " = ",
                    );
                }
            }
        }
        _ => {
            codegen_print_indentation_spaces(
                output,
                codegen_new_line,
                codegen_newline_looking_for_spaces,
                codegen_indent,
                false,
            );
            if target_lang == "js" {
                codegen_output(
                    output,
                    codegen_new_line,
                    codegen_newline_looking_for_spaces,
                    &format!("StageL_{codegen_routine_name}("),
                );
            } else if target_lang == "bash" {
                if *codegen_new_line {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        &format!("StageL_{codegen_routine_name} "),
                    );
                } else {
                    codegen_output(
                        output,
                        codegen_new_line,
                        codegen_newline_looking_for_spaces,
                        &format!("\"$(StageL_{codegen_routine_name} "),
                    );
                    *codegen_invocation_level =
                        (*codegen_invocation_level).saturating_add(1);
                }
            }
        }
    }
    codegen_routine_type.clear();
    codegen_routine_name.clear();
    codegen_arg_list.clear();
    Ok(())
}
